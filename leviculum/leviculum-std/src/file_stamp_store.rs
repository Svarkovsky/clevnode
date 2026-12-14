//! Python RNS 1.6.2 drop-in compatible destination stamp persistence.
//!
//! Stores each destination's 14-byte announce proof-of-work stamp under
//! `<storage_path>/stamps/<dest_hash_hex>.dstamp` using the exact MessagePack
//! map layout from Python `RNS/Stamps.py` (`store_destination_stamp` /
//! `load_destination_stamp`):
//!
//! ```text
//! {
//!     "v": 1,
//!     "stamp": <14-byte bin>,
//!     "value": <float64>,
//!     "generated": <unix-timestamp float64>,
//! }
//! ```
//!
//! Files are written atomically (`<hex>.dstamp.tmp` -> `sync_all` -> rename)
//! so embedded routers running on flash/USB storage never leave a torn stamp
//! file across power loss.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use leviculum_core::stamps::{
    fp_to_cost, generate_stamp_fp_cancellable, stamp_valid_fp, stamp_value_fp, DST_STAMP_LEN,
};
use rand_core::{OsRng, RngCore};
use rmpv::Value;

const STAMP_FORMAT_VERSION: u64 = 1;

/// Compute the on-disk path `<storage_path>/stamps/<dest_hash_hex>.dstamp`.
pub fn destination_stamp_path(storage_path: &Path, dest_hash: &[u8; 16]) -> PathBuf {
    let mut hex = String::with_capacity(32 + 7);
    for b in dest_hash {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{:02x}", b);
    }
    hex.push_str(".dstamp");
    storage_path.join("stamps").join(hex)
}

/// Encode a `.dstamp` MessagePack payload matching Python `RNS.Stamps.store_destination_stamp`.
pub fn encode_dstamp(stamp: &[u8; DST_STAMP_LEN], value: f64, generated: f64) -> Vec<u8> {
    let map = Value::Map(vec![
        (Value::String("v".into()), Value::from(STAMP_FORMAT_VERSION)),
        (Value::String("stamp".into()), Value::Binary(stamp.to_vec())),
        (Value::String("value".into()), Value::F64(value)),
        (Value::String("generated".into()), Value::F64(generated)),
    ]);
    let mut buf = Vec::with_capacity(96);
    let _ = rmpv::encode::write_value(&mut buf, &map);
    buf
}

/// Decode a `.dstamp` MessagePack payload, returning the 14-byte stamp when
/// `"v" == 1` and `"stamp"` is exactly 14 bytes.
pub fn decode_dstamp(data: &[u8]) -> Option<[u8; DST_STAMP_LEN]> {
    let value = rmpv::decode::read_value(&mut &data[..]).ok()?;
    let Value::Map(entries) = value else {
        return None;
    };

    let mut version: Option<u64> = None;
    let mut stamp: Option<[u8; DST_STAMP_LEN]> = None;

    for (k, v) in entries {
        let Some(key) = k.as_str() else {
            continue;
        };
        match key {
            "v" => version = v.as_u64(),
            "stamp" => {
                if let Value::Binary(bytes) = v {
                    if bytes.len() == DST_STAMP_LEN {
                        let mut arr = [0u8; DST_STAMP_LEN];
                        arr.copy_from_slice(&bytes);
                        stamp = Some(arr);
                    } else {
                        return None;
                    }
                } else {
                    return None;
                }
            }
            _ => {}
        }
    }

    if version != Some(STAMP_FORMAT_VERSION) {
        return None;
    }
    stamp
}

/// Persist a 14-byte destination stamp atomically to
/// `<storage_path>/stamps/<dest_hash_hex>.dstamp`.
pub fn store_destination_stamp(
    storage_path: &Path,
    dest_hash: &[u8; 16],
    stamp: &[u8; DST_STAMP_LEN],
    value_fp: u32,
) -> io::Result<PathBuf> {
    let path = destination_stamp_path(storage_path, dest_hash);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let generated = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    let value = fp_to_cost(value_fp.min(u16::MAX as u32) as u16);
    let payload = encode_dstamp(stamp, value, generated);

    let tmp_path = path.with_extension("dstamp.tmp");
    {
        let mut f = fs::File::create(&tmp_path)?;
        f.write_all(&payload)?;
        f.sync_all()?;
    }
    fs::rename(&tmp_path, &path)?;
    Ok(path)
}

/// Generate a 14-byte destination stamp (`expand_rounds = 0`) using up to
/// `max_threads` worker threads (or `available_parallelism().min(4)` when 0).
///
/// On single-core embedded MIPS routers this runs directly on the caller's
/// thread with zero extra thread/stack overhead; on multi-core hosts it scales
/// linearly across cores and aborts cleanly if `cancel` is set.
pub fn generate_stamp_parallel(
    material: &[u8],
    target_cost_fp: u16,
    max_threads: usize,
    cancel: &Arc<AtomicBool>,
) -> Option<([u8; DST_STAMP_LEN], u32)> {
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let workers = if max_threads == 0 {
        cores.min(4).max(1)
    } else {
        max_threads.min(cores).max(1)
    };

    if workers <= 1 {
        let mut seed = [0u8; DST_STAMP_LEN];
        OsRng.fill_bytes(&mut seed);
        return generate_stamp_fp_cancellable(material, target_cost_fp, seed, || {
            cancel.load(Ordering::Relaxed)
        });
    }

    let found = Arc::new(AtomicBool::new(false));
    let result: Arc<Mutex<Option<([u8; DST_STAMP_LEN], u32)>>> = Arc::new(Mutex::new(None));
    let material_vec = material.to_vec();

    std::thread::scope(|scope| {
        for idx in 0..workers {
            let mat = &material_vec;
            let found = Arc::clone(&found);
            let cancel = Arc::clone(cancel);
            let result = Arc::clone(&result);
            let mut seed = [0u8; DST_STAMP_LEN];
            OsRng.fill_bytes(&mut seed);
            seed[0] ^= idx as u8;

            let _ = std::thread::Builder::new()
                .name(format!("lev-dstamp-{idx}"))
                .spawn_scoped(scope, move || {
                    if let Some(hit) = generate_stamp_fp_cancellable(
                        mat,
                        target_cost_fp,
                        seed,
                        || found.load(Ordering::Relaxed) || cancel.load(Ordering::Relaxed),
                    ) {
                        if !found.swap(true, Ordering::Relaxed) {
                            if let Ok(mut guard) = result.lock() {
                                *guard = Some(hit);
                            }
                        }
                    }
                });
        }
    });

    result.lock().ok().and_then(|g| *g)
}

/// Load and cryptographically verify a persisted destination stamp from
/// `<storage_path>/stamps/<dest_hash_hex>.dstamp`.
///
/// Returns `Some((stamp, actual_value_fp))` only if the file parses cleanly and
/// satisfies `stamp_valid_fp(material, &stamp, min_cost_fp)`.
pub fn load_destination_stamp(
    storage_path: &Path,
    dest_hash: &[u8; 16],
    material: &[u8],
    min_cost_fp: u16,
) -> Option<([u8; DST_STAMP_LEN], u32)> {
    let path = destination_stamp_path(storage_path, dest_hash);
    let bytes = fs::read(&path).ok()?;
    let stamp = decode_dstamp(&bytes)?;
    if !stamp_valid_fp(material, &stamp, min_cost_fp) {
        return None;
    }
    let val_fp = stamp_value_fp(material, &stamp);
    Some((stamp, val_fp))
}

#[cfg(test)]
mod tests {
    use super::*;
    use leviculum_core::stamps::{cost_to_fp, generate_stamp_fp_seeded};

    #[test]
    fn roundtrip_store_and_load_dstamp() {
        let dir = tempfile::tempdir().unwrap();
        let dest_hash = [0xABu8; 16];
        let material = [0xCDu8; 90];
        let target = cost_to_fp(10.0);

        let (stamp, val_fp) = generate_stamp_fp_seeded(&material, target, [1u8; DST_STAMP_LEN]);
        let path = store_destination_stamp(dir.path(), &dest_hash, &stamp, val_fp).unwrap();
        assert!(path.exists());

        let (loaded, loaded_val) =
            load_destination_stamp(dir.path(), &dest_hash, &material, target).unwrap();
        assert_eq!(loaded, stamp);
        assert_eq!(loaded_val, val_fp);

        // Rejects stamp if material does not match
        let wrong_material = [0xEEu8; 90];
        assert!(load_destination_stamp(dir.path(), &dest_hash, &wrong_material, target).is_none());
    }
}
