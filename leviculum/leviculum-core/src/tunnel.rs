//! Tunnel bookkeeping for path restoration across TCP reconnects (Codeberg #64).
//!
//! Mirrors Python-RNS `RNS.Transport` tunnel handling (Transport.py:119,
//! 2284-2393). A tunnel is a stable association between a transport peer and
//! the paths learned over the connection to it. The peer identity plus its
//! interface hash form a `tunnel_id` that survives socket drops, so when a
//! flapping TCP client reconnects and re-runs the `rnstransport.tunnel.synthesize`
//! handshake, the paths it previously carried are restored immediately without
//! waiting for a fresh announce.
//!
//! Interface isolation: the `tunnel_id` is synthesized by the TCP interface
//! (peer public key + interface hash, both media-specific). The table below and
//! the association/restore logic in `transport` are media-agnostic and keyed
//! only on the opaque `tunnel_id` the interface supplies.

use crate::constants::{MDU, RANDOM_HASHBYTES, TRUNCATED_HASHBYTES};
use crate::resource::msgpack;
use crate::stamps::quantize_cost;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

/// Tunnel table entries live eight hours if unused (Python `TUNNEL_TIMEOUT`,
/// Transport.py:93).
pub const TUNNEL_TIMEOUT_MS: u64 = 8 * 60 * 60 * 1000;

/// Tunnel path entries live eight hours if unused (Python `TUNNEL_PATH_TIMEOUT`,
/// Transport.py:94).
pub const TUNNEL_PATH_TIMEOUT_MS: u64 = 8 * 60 * 60 * 1000;

/// A `tunnel_id` is a full (untruncated) SHA-256 hash (Python
/// `Identity.full_hash`, Transport.py:2291).
pub const TUNNEL_ID_LEN: usize = 32;

// Wire layout of the `rnstransport.tunnel.synthesize` PLAIN broadcast payload
// (Python Transport.py:2296, 2310-2318). All lengths are byte counts.

/// Peer transport identity public key (`Identity.KEYSIZE//8`).
pub const SYNTH_PUBKEY_LEN: usize = 64;
/// Peer interface hash (`Identity.HASHLENGTH//8`).
pub const SYNTH_IFHASH_LEN: usize = 32;
/// Anti-replay random hash (`Reticulum.TRUNCATED_HASHLENGTH//8`).
pub const SYNTH_RANDHASH_LEN: usize = 16;
/// Ed25519 signature over `pubkey || ifhash || randhash` (`Identity.SIGLENGTH//8`).
pub const SYNTH_SIG_LEN: usize = 64;
/// Total synthesize payload length.
pub const SYNTH_TOTAL_LEN: usize =
    SYNTH_PUBKEY_LEN + SYNTH_IFHASH_LEN + SYNTH_RANDHASH_LEN + SYNTH_SIG_LEN;

/// A path snapshot held against a tunnel so it can be restored on reconnect.
///
/// Mirrors the Python tunnel-path list `[timestamp, received_from, hops,
/// expires, random_blobs, receiving_interface, packet_hash]` (Transport.py:2029),
/// keeping only the fields required to rebuild a path-table entry. The receiving
/// interface is deliberately not stored: on restore the path is re-homed onto
/// whichever interface completed the reconnect handshake.
#[derive(Clone, Debug)]
pub struct TunnelPathEntry {
    /// Hop count to the destination.
    pub hops: u8,
    /// Absolute expiry (ms, clock epoch) inherited from the original path.
    pub expires_ms: u64,
    /// Random blobs seen for this destination (announce emission timebase).
    pub random_blobs: Vec<[u8; RANDOM_HASHBYTES]>,
    /// Next relay hop (announce transport id), if any.
    pub next_hop: Option<[u8; TRUNCATED_HASHBYTES]>,
    /// When this snapshot was last refreshed (ms, clock epoch); drives the
    /// per-path eight-hour timeout.
    pub timestamp_ms: u64,
}

/// A tunnel: a set of paths associated with a reconnectable peer.
///
/// Mirrors the Python tunnel entry `[tunnel_id, interface, paths, expires]`
/// (Transport.py:2345). The interface index is `None` while the tunnel is
/// dormant (peer disconnected); the paths persist so they can be restored when
/// the peer returns.
#[derive(Clone, Debug)]
pub struct TunnelEntry {
    /// Interface index currently carrying this tunnel, or `None` when dormant.
    pub interface_index: Option<usize>,
    /// Paths learned over this tunnel, keyed by destination hash.
    pub paths: BTreeMap<[u8; TRUNCATED_HASHBYTES], TunnelPathEntry>,
    /// Absolute tunnel expiry (ms, clock epoch); refreshed on each association.
    pub expires_ms: u64,
}

impl TunnelEntry {
    /// Create an empty tunnel bound to `interface_index`, expiring at `expires_ms`.
    pub fn new(interface_index: Option<usize>, expires_ms: u64) -> Self {
        Self {
            interface_index,
            paths: BTreeMap::new(),
            expires_ms,
        }
    }
}

const EXT_KEY_TRANSPORT: u64 = 0x01;
const EXT_KEY_PR_COST: u64 = 0xFA;
const EXT_KEY_DST_COST: u64 = 0xFB;
const EXT_KEY_TRANSPORT_VERS: u64 = 0xFC;
const EXT_KEY_TRANSPORT_IMPL: u64 = 0xFD;

/// Extended transport metadata carried after the signature in RNS 1.6.x
/// `rnstransport.tunnel.synthesize` packets (`Transport.py:3175-3192`).
#[derive(Clone, Debug, PartialEq)]
pub struct TunnelExtInfo {
    /// Implementation identifier (`0xFD`, e.g. `"leviculum"` or `"RNS"`).
    pub impl_name: String,
    /// Implementation version string (`0xFC`, e.g. `"0.8.1"`).
    pub impl_version: String,
    /// Whether the sender has transport enabled (`0x01`).
    pub transport_enabled: bool,
    /// Sender's destination stamp cost (`0xFB`).
    pub dst_cost: f64,
    /// Sender's path-request stamp cost (`0xFA`).
    pub pr_cost: f64,
}

impl TunnelExtInfo {
    /// Encode as the 5-entry integer-keyed msgpack map expected by RNS 1.6.1.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(64);
        // 5-element fixmap (0x85) matching Python insertion order.
        out.push(0x85);
        msgpack::write_uint(&mut out, EXT_KEY_TRANSPORT_IMPL);
        msgpack::write_str(&mut out, &self.impl_name);
        msgpack::write_uint(&mut out, EXT_KEY_TRANSPORT_VERS);
        msgpack::write_str(&mut out, &self.impl_version);
        msgpack::write_uint(&mut out, EXT_KEY_TRANSPORT);
        msgpack::write_bool(&mut out, self.transport_enabled);
        msgpack::write_uint(&mut out, EXT_KEY_DST_COST);
        msgpack::write_float64(&mut out, quantize_cost(self.dst_cost));
        msgpack::write_uint(&mut out, EXT_KEY_PR_COST);
        msgpack::write_float64(&mut out, quantize_cost(self.pr_cost));
        out
    }

    /// Decode and validate a received tunnel synthesis `ext_payload`.
    ///
    /// Mirrors RNS 1.6.1 `Transport.tunnel_synthesize_handler`: requires a
    /// complete msgpack map containing `0xFD`, `0xFC`, `0x01`, `0xFB`, `0xFA`
    /// with strict types (float for costs, bool for transport, non-empty
    /// implementation name and dotted-numeric version).
    pub fn decode(data: &[u8]) -> Option<Self> {
        let mut pos = 0usize;
        let tag = *data.get(pos)?;
        let count = if tag & 0xf0 == 0x80 {
            pos += 1;
            (tag & 0x0f) as usize
        } else if tag == 0xde {
            pos += 1;
            msgpack::read_be_u16(data, &mut pos)? as usize
        } else {
            return None;
        };

        let mut impl_name: Option<String> = None;
        let mut impl_version: Option<String> = None;
        let mut transport_enabled: Option<bool> = None;
        let mut dst_cost: Option<f64> = None;
        let mut pr_cost: Option<f64> = None;

        for _ in 0..count {
            let key = msgpack::read_msgpack_uint(data, &mut pos)?;
            match key {
                EXT_KEY_TRANSPORT_IMPL => {
                    let s = core::str::from_utf8(msgpack::read_msgpack_str(data, &mut pos)?).ok()?;
                    impl_name = Some(s.into());
                }
                EXT_KEY_TRANSPORT_VERS => {
                    let s = core::str::from_utf8(msgpack::read_msgpack_str(data, &mut pos)?).ok()?;
                    impl_version = Some(s.into());
                }
                EXT_KEY_TRANSPORT => {
                    transport_enabled = Some(msgpack::read_bool(data, &mut pos)?);
                }
                EXT_KEY_DST_COST => {
                    let f = msgpack::read_float64(data, &mut pos)?;
                    if !f.is_finite() {
                        return None;
                    }
                    dst_cost = Some(quantize_cost(f));
                }
                EXT_KEY_PR_COST => {
                    let f = msgpack::read_float64(data, &mut pos)?;
                    if !f.is_finite() {
                        return None;
                    }
                    pr_cost = Some(quantize_cost(f));
                }
                _ => msgpack::skip_msgpack_value(data, &mut pos)?,
            }
        }

        if pos != data.len() {
            return None;
        }

        let impl_name = impl_name?;
        if impl_name.is_empty() {
            return None;
        }
        let impl_version = impl_version?;
        let has_valid_version = impl_version
            .trim()
            .split('.')
            .next()
            .is_some_and(|c| c.as_bytes().first().is_some_and(u8::is_ascii_digit));
        if !has_valid_version {
            return None;
        }

        Some(Self {
            impl_name,
            impl_version,
            transport_enabled: transport_enabled?,
            dst_cost: dst_cost?,
            pr_cost: pr_cost?,
        })
    }
}

/// Borrowed view over a parsed synthesize payload, prior to signature validation.
pub struct SynthesizePayload<'a> {
    /// Peer transport identity public key (64 bytes).
    pub public_key: &'a [u8],
    /// Peer interface hash (32 bytes).
    pub interface_hash: &'a [u8],
    /// Anti-replay random hash (16 bytes).
    pub random_hash: &'a [u8],
    /// Signature over `public_key || interface_hash || random_hash || ext_payload` (64 bytes).
    pub signature: &'a [u8],
    /// Optional trailing msgpack `ext_payload` added in RNS 1.6.x (empty for pre-1.6 peers).
    pub ext_payload: &'a [u8],
}

impl<'a> SynthesizePayload<'a> {
    /// Split a raw synthesize payload into its fields.
    ///
    /// Accepts payloads from [`SYNTH_TOTAL_LEN`] (176 bytes, pre-1.6) up to
    /// [`MDU`] (464 bytes, RNS 1.6.x with `ext_payload`), matching Python's
    /// length gate (`Transport.py:3219-3222`).
    pub fn parse(data: &'a [u8]) -> Option<Self> {
        if data.len() < SYNTH_TOTAL_LEN || data.len() > MDU {
            return None;
        }
        let (public_key, rest) = data.split_at(SYNTH_PUBKEY_LEN);
        let (interface_hash, rest) = rest.split_at(SYNTH_IFHASH_LEN);
        let (random_hash, rest) = rest.split_at(SYNTH_RANDHASH_LEN);
        let (signature, ext_payload) = rest.split_at(SYNTH_SIG_LEN);
        Some(Self {
            public_key,
            interface_hash,
            random_hash,
            signature,
            ext_payload,
        })
    }

    /// The bytes covered by the signature: `public_key || interface_hash ||
    /// random_hash || ext_payload` (Python `signed_data`, Transport.py:3240).
    pub fn signed_data(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(
            SYNTH_PUBKEY_LEN + SYNTH_IFHASH_LEN + SYNTH_RANDHASH_LEN + self.ext_payload.len(),
        );
        out.extend_from_slice(self.public_key);
        out.extend_from_slice(self.interface_hash);
        out.extend_from_slice(self.random_hash);
        out.extend_from_slice(self.ext_payload);
        out
    }
}

/// Derive the `tunnel_id` from a peer public key and interface hash.
///
/// `tunnel_id = full_hash(public_key || interface_hash)` (Python
/// Transport.py:2290-2291). Media-agnostic: the caller supplies the two byte
/// strings; the interface owns where they come from.
pub fn compute_tunnel_id(public_key: &[u8], interface_hash: &[u8]) -> [u8; TUNNEL_ID_LEN] {
    let mut buf = Vec::with_capacity(public_key.len() + interface_hash.len());
    buf.extend_from_slice(public_key);
    buf.extend_from_slice(interface_hash);
    crate::crypto::full_hash(&buf)
}

/// Build the payload of a pre-1.6 `rnstransport.tunnel.synthesize` packet (176 bytes).
pub fn build_synthesize_payload(
    identity: &crate::identity::Identity,
    interface_hash: &[u8; SYNTH_IFHASH_LEN],
    random_hash: &[u8; SYNTH_RANDHASH_LEN],
) -> Result<Vec<u8>, crate::identity::IdentityError> {
    build_synthesize_payload_with_ext(identity, interface_hash, random_hash, None)
}

/// Build the payload of a `rnstransport.tunnel.synthesize` packet with optional
/// RNS 1.6.x extended metadata (`ext_payload`).
///
/// Layout matches Python `synthesize_tunnel` (`Transport.py:3175-3192`):
/// `public_key || interface_hash || random_hash || signature || ext_payload`,
/// where the signature covers `public_key || interface_hash || random_hash || ext_payload`.
pub fn build_synthesize_payload_with_ext(
    identity: &crate::identity::Identity,
    interface_hash: &[u8; SYNTH_IFHASH_LEN],
    random_hash: &[u8; SYNTH_RANDHASH_LEN],
    ext_info: Option<&TunnelExtInfo>,
) -> Result<Vec<u8>, crate::identity::IdentityError> {
    let ext_bytes = ext_info.map(TunnelExtInfo::encode).unwrap_or_default();
    let public_key = identity.public_key_bytes();
    let mut signed = Vec::with_capacity(
        SYNTH_PUBKEY_LEN + SYNTH_IFHASH_LEN + SYNTH_RANDHASH_LEN + ext_bytes.len(),
    );
    signed.extend_from_slice(&public_key);
    signed.extend_from_slice(interface_hash);
    signed.extend_from_slice(random_hash);
    signed.extend_from_slice(&ext_bytes);

    let signature = identity.sign(&signed)?;

    let mut out = Vec::with_capacity(SYNTH_TOTAL_LEN + ext_bytes.len());
    out.extend_from_slice(&public_key);
    out.extend_from_slice(interface_hash);
    out.extend_from_slice(random_hash);
    out.extend_from_slice(&signature);
    out.extend_from_slice(&ext_bytes);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::Identity;

    fn hx(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn ext_info_encode_matches_python_161_vector() {
        let info = TunnelExtInfo {
            impl_name: "leviculum".into(),
            impl_version: "0.8.1".into(),
            transport_enabled: true,
            dst_cost: 0.0,
            pr_cost: 0.0,
        };
        let expected_ext =
            "85ccfda96c65766963756c756dccfca5302e382e3101c3ccfbcb0000000000000000ccfacb0000000000000000";
        let encoded = info.encode();
        assert_eq!(encoded, hx(expected_ext));
        assert_eq!(TunnelExtInfo::decode(&encoded), Some(info));
    }

    #[test]
    fn synthesize_payload_validates_python_161_packet() {
        const DATA_HEX: &str = "6c4f69fe0b896b5fdc28211deef873f92e07bf522f035c48f80e61ab1b26224a4c457550f1f18eb5a537f6d1df06a4ed7b06c1676668468efdfda49b8b123a84000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f101112131415161718191a1b1c1d1e1fad691b400558f710eca1999ffb638b7c0e15ba724ad55a89374c2bda3f88b00a6db852144fee7963ffe160e4ea8519724437e4b2b629e5ca891d331b4d40f90285ccfda96c65766963756c756dccfca5302e382e3101c3ccfbcb0000000000000000ccfacb0000000000000000";
        let raw = hx(DATA_HEX);
        let parsed = SynthesizePayload::parse(&raw).expect("1.6.1 synthesize packet must parse");
        assert_eq!(parsed.ext_payload.len(), 45);

        let peer = Identity::from_public_key_bytes(parsed.public_key).expect("pubkey");
        assert!(peer.verify(&parsed.signed_data(), parsed.signature).unwrap());

        let info = TunnelExtInfo::decode(parsed.ext_payload).expect("ext_payload must decode");
        assert_eq!(info.impl_name, "leviculum");
        assert_eq!(info.impl_version, "0.8.1");
        assert!(info.transport_enabled);
        assert_eq!(info.dst_cost, 0.0);
        assert_eq!(info.pr_cost, 0.0);
    }

    #[test]
    fn ext_info_rejects_int_cost_and_missing_fields_and_oversized_payload() {
        // Length > MDU is rejected cleanly.
        let oversized = alloc::vec![0u8; MDU + 1];
        assert!(SynthesizePayload::parse(&oversized).is_none());

        // Missing keys fail decode.
        let short_map = [0x81u8, 0x01, 0xc3];
        assert!(TunnelExtInfo::decode(&short_map).is_none());

        // Cost encoded as integer rather than float fails strict decode (matches Python 1.6.1).
        let int_cost_hex = "85ccfda3524e53ccfca5312e362e3101c3ccfb00ccfacb0000000000000000";
        assert!(TunnelExtInfo::decode(&hx(int_cost_hex)).is_none());
    }
}
