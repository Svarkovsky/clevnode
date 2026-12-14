//! Offline RNS 1.6.2+ destination stamp pre-generator.
//!
//! Pre-mines a 14-byte destination stamp (`expand_rounds = 0`, default target
//! value `25.0`) on a fast desktop/server CPU and saves it atomically in the
//! exact Python RNS 1.6.2 `.dstamp` format:
//! `<storage>/stamps/<dest_hash_hex>.dstamp`
//!
//! Copy that file onto an embedded router (e.g. MIPS) before first boot so the
//! router announces immediately without spending minutes mining PoW on CPU.
//!
//! Usage:
//!   leviculum-stampgen --identity <identity_file> --app <app_name> \
//!       [--aspects a,b] --storage <storage_dir> [--value 25.0] [--threads 0]

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;

use leviculum_core::stamps::{cost_to_fp, fp_to_cost, DEFAULT_DESTINATION_VALUE_FP};
use leviculum_core::{Destination, DestinationType, Direction, Identity};
use leviculum_std::file_stamp_store::{
    destination_stamp_path, generate_stamp_parallel, load_destination_stamp,
    store_destination_stamp,
};

fn usage() -> ! {
    eprintln!(
        "Usage: leviculum-stampgen --identity <file> --app <name> [--aspects a,b] --storage <dir> [--value 25.0] [--threads 0] [--force]"
    );
    std::process::exit(2);
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut s, "{:02x}", b);
    }
    s
}

fn main() {
    let mut identity_path: Option<PathBuf> = None;
    let mut app_name: Option<String> = None;
    let mut aspects: Vec<String> = Vec::new();
    let mut storage_dir: Option<PathBuf> = None;
    let mut target_fp: u16 = DEFAULT_DESTINATION_VALUE_FP;
    let mut threads: usize = 0;
    let mut force = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--identity" => identity_path = args.next().map(PathBuf::from),
            "--app" => app_name = args.next(),
            "--aspects" => {
                if let Some(v) = args.next() {
                    aspects = v
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
            }
            "--storage" => storage_dir = args.next().map(PathBuf::from),
            "--value" => {
                let v: f64 = args
                    .next()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or_else(|| usage());
                target_fp = cost_to_fp(v);
            }
            "--threads" => {
                threads = args
                    .next()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or_else(|| usage());
            }
            "--force" => force = true,
            "-h" | "--help" => usage(),
            other => {
                eprintln!("Unknown argument: {other}");
                usage();
            }
        }
    }

    let id_path = identity_path.unwrap_or_else(|| usage());
    let app = app_name.unwrap_or_else(|| usage());
    let storage = storage_dir.unwrap_or_else(|| usage());

    let raw_key = std::fs::read(&id_path).unwrap_or_else(|e| {
        eprintln!("Failed to read identity {}: {e}", id_path.display());
        std::process::exit(1);
    });
    let identity = Identity::from_private_key_bytes(&raw_key).unwrap_or_else(|e| {
        eprintln!("Invalid Reticulum identity {}: {e:?}", id_path.display());
        std::process::exit(1);
    });

    let aspect_refs: Vec<&str> = aspects.iter().map(String::as_str).collect();
    let dest = Destination::new(
        Some(identity),
        Direction::In,
        DestinationType::Single,
        &app,
        &aspect_refs,
    )
    .unwrap_or_else(|e| {
        eprintln!("Failed to construct destination: {e:?}");
        std::process::exit(1);
    });

    let dest_hash = *dest.hash().as_bytes();
    let material = dest
        .stamp_material()
        .expect("SINGLE destination must have stamp material");
    let out_path = destination_stamp_path(&storage, &dest_hash);

    if !force {
        if let Some((_existing, val_fp)) =
            load_destination_stamp(&storage, &dest_hash, &material, target_fp)
        {
            println!(
                "Existing valid stamp at {} (dest={}, value={:.4})",
                out_path.display(),
                hex(&dest_hash),
                fp_to_cost(val_fp.min(u16::MAX as u32) as u16)
            );
            return;
        }
    }

    let target_f64 = fp_to_cost(target_fp);
    eprintln!(
        "Mining RNS 1.6+ destination stamp for {} (target={:.2}, threads={})...",
        hex(&dest_hash),
        target_f64,
        if threads == 0 {
            "auto".to_string()
        } else {
            threads.to_string()
        }
    );

    let t0 = Instant::now();
    let cancel = Arc::new(AtomicBool::new(false));
    let (stamp, val_fp) = generate_stamp_parallel(&material, target_fp, threads, &cancel)
        .expect("stamp generation should not be cancelled");
    let elapsed = t0.elapsed();

    store_destination_stamp(&storage, &dest_hash, &stamp, val_fp).unwrap_or_else(|e| {
        eprintln!("Failed to write {}: {e}", out_path.display());
        std::process::exit(1);
    });

    println!(
        "Saved {} (dest={}, stamp={}, value={:.4}, elapsed={:.2}s)",
        out_path.display(),
        hex(&dest_hash),
        hex(&stamp),
        fp_to_cost(val_fp.min(u16::MAX as u32) as u16),
        elapsed.as_secs_f64()
    );
}
