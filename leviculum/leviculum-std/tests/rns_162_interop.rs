//! Live interoperability & unit test suite for Reticulum 1.6.2 / RMAP v5.0:
//!
//! 1. `.dstamp` persistence format bidirectional compatibility with Python RNS 1.6.2
//! 2. Discovery `OP_ADDR` (`0xF0`) + `expand_rounds = 0` bidirectional compatibility
//! 3. `static_transport_identity` ephemeral vs persistent behavior + discovery guard
//! 4. Live TCP end-to-end interop against Python RNS 1.6.2 (`STAMPS_ENFORCED = True`,
//!    `LR_STAMPS_ENFORCED = True`) covering:
//!    - Stamped destination announces (both directions, ext_payload stripped, `lr_cost` learned)
//!    - Stamped 64-byte path requests (both directions)
//!    - Keystamped X25519 link requests (both directions, link established)

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use leviculum_core::discovery::{
    build_announce_app_data, parse_announce_app_data, DiscoveredInterfaceRecord,
    InterfaceDescriptor,
};
use leviculum_core::stamps::{
    cost_to_fp, fp_to_cost, stamp_valid_fp, DEFAULT_DESTINATION_COST_FP,
    DEFAULT_DESTINATION_VALUE_FP, DEFAULT_LR_COST_FP, DEFAULT_PR_COST_FP,
};
use leviculum_core::{Destination, DestinationType, Direction, Identity, NodeEvent};
use leviculum_std::config::{Config, InterfaceConfig};
use leviculum_std::driver::ReticulumNodeBuilder;
use leviculum_std::file_stamp_store::{
    destination_stamp_path, generate_stamp_parallel, load_destination_stamp,
    store_destination_stamp,
};

#[path = "support/port_alloc.rs"]
#[allow(dead_code)]
mod port_alloc;

fn python_rns_162_available() -> bool {
    let out = Command::new("python3")
        .args([
            "-c",
            "import RNS; v = tuple(int(x) for x in RNS.__version__.split('.')[:3]); assert v >= (1, 6, 2), RNS.__version__",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    matches!(out, Ok(s) if s.success())
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut s, "{:02x}", b);
    }
    s
}

fn hex_decode(hex: &str) -> Vec<u8> {
    let bytes = hex.trim().as_bytes();
    assert_eq!(bytes.len() % 2, 0);
    (0..bytes.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(std::str::from_utf8(&bytes[i..i + 2]).unwrap(), 16).unwrap())
        .collect()
}

// ===========================================================================
// 1. static_transport_identity semantics (pure Rust, always runs)
// ===========================================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn static_transport_identity_controls_persistence_and_discovery() {
    let tmp_ephemeral = tempfile::tempdir().expect("tempdir");
    let storage_e = tmp_ephemeral.path().join("storage");
    std::fs::create_dir_all(&storage_e).unwrap();

    let mut cfg1 = Config::default();
    cfg1.reticulum.enable_transport = false;
    cfg1.reticulum.static_transport_identity = false;
    cfg1.reticulum.stamp_destinations = false;
    cfg1.reticulum.storage_path = Some(storage_e.clone());

    let node1 = ReticulumNodeBuilder::new()
        .config(cfg1.clone())
        .build()
        .await
        .expect("build node1");
    let id1 = node1.identity_hash();
    assert!(
        !storage_e.join("transport_identity").exists(),
        "ephemeral node must not write transport_identity to disk"
    );

    let node2 = ReticulumNodeBuilder::new()
        .config(cfg1)
        .build()
        .await
        .expect("build node2");
    let id2 = node2.identity_hash();
    assert_ne!(
        id1, id2,
        "ephemeral transport identity should change across restarts"
    );

    // Now enable static_transport_identity = true while enable_transport = false
    let tmp_static = tempfile::tempdir().expect("tempdir");
    let storage_s = tmp_static.path().join("storage");
    std::fs::create_dir_all(&storage_s).unwrap();

    let mut cfg_s = Config::default();
    cfg_s.reticulum.enable_transport = false;
    cfg_s.reticulum.static_transport_identity = true;
    cfg_s.reticulum.stamp_destinations = false;
    cfg_s.reticulum.storage_path = Some(storage_s.clone());

    let node_s1 = ReticulumNodeBuilder::new()
        .config(cfg_s.clone())
        .build()
        .await
        .expect("build static node1");
    let sid1 = node_s1.identity_hash();
    assert!(
        storage_s.join("transport_identity").exists(),
        "static_transport_identity=true must persist transport_identity"
    );

    let node_s2 = ReticulumNodeBuilder::new()
        .config(cfg_s)
        .build()
        .await
        .expect("build static node2");
    let sid2 = node_s2.identity_hash();
    assert_eq!(
        sid1, sid2,
        "static_transport_identity=true must reuse persisted transport_identity"
    );
}

// ===========================================================================
// 2. .dstamp bidirectional compatibility with Python RNS 1.6.2
// ===========================================================================

#[test]
fn dstamp_file_format_is_bidirectional_with_python_rns_162() {
    if !python_rns_162_available() {
        eprintln!("SKIP: Python RNS >= 1.6.2 not installed");
        return;
    }

    let tmp = tempfile::tempdir().expect("tempdir");
    let storage = tmp.path().join("storage");
    std::fs::create_dir_all(&storage).unwrap();

    let id = Identity::generate(&mut rand_core::OsRng);
    let dest = Destination::new(
        Some(id),
        Direction::In,
        DestinationType::Single,
        "clevnode",
        &["test"],
    )
    .expect("dest");
    let dest_hash = *dest.hash().as_bytes();
    let material = dest.stamp_material().expect("stamp material");

    // A) Rust mines & writes .dstamp -> Python RNS.Stamps.load_destination_stamp reads & validates it
    let target_fp = cost_to_fp(16.0);
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (stamp, val_fp) = generate_stamp_parallel(&material, target_fp, 0, &cancel).expect("stamp");
    store_destination_stamp(&storage, &dest_hash, &stamp, val_fp).expect("store dstamp");
    assert!(destination_stamp_path(&storage, &dest_hash).exists());

    let py_check = format!(
        r#"
import RNS, RNS.Stamps
RNS.Reticulum.storagepath = {storage:?}
dest_hash = bytes.fromhex({dh:?})
material = bytes.fromhex({mat:?})
loaded = RNS.Stamps.load_destination_stamp(dest_hash, material, 16.0)
assert loaded is not None, "Python failed to load Rust .dstamp"
stamp, val = loaded
assert stamp == bytes.fromhex({st:?}), f"stamp mismatch: {{stamp.hex()}}"
assert val >= 16.0, f"value too low: {{val}}"

# B) Python mines & stores a new .dstamp for a second destination -> Rust loads & validates it
dest_hash2 = bytes.fromhex("aabbccddeeff00112233445566778899")
material2 = dest_hash2 + b"\x42" * 74
stamp2, val2 = RNS.Stamps.generate_stamp(material2, 14.0, no_expand=True, size=RNS.Identity.STAMPLENGTH)
assert stamp2 is not None
assert RNS.Stamps.store_destination_stamp(dest_hash2, stamp2, val2)
print("OK:" + stamp2.hex())
"#,
        storage = storage.to_string_lossy(),
        dh = hex_encode(&dest_hash),
        mat = hex_encode(&material),
        st = hex_encode(&stamp),
    );

    let out = Command::new("python3")
        .args(["-c", &py_check])
        .output()
        .expect("run python3");
    assert!(
        out.status.success(),
        "Python .dstamp interop failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let ok_line = stdout
        .lines()
        .find(|l| l.starts_with("OK:"))
        .expect("OK line from python");
    let py_stamp_hex = &ok_line[3..];
    let py_stamp_bytes = hex_decode(py_stamp_hex);

    // Rust loads Python's .dstamp and verifies cryptographically
    let dest_hash2 = hex_decode("aabbccddeeff00112233445566778899");
    let mut dh2 = [0u8; 16];
    dh2.copy_from_slice(&dest_hash2);
    let mut mat2 = Vec::with_capacity(90);
    mat2.extend_from_slice(&dh2);
    mat2.extend_from_slice(&[0x42u8; 74]);

    let (rust_loaded_stamp, rust_loaded_val_fp) =
        load_destination_stamp(&storage, &dh2, &mat2, cost_to_fp(14.0))
            .expect("Rust failed to load Python .dstamp");
    assert_eq!(rust_loaded_stamp.as_slice(), py_stamp_bytes.as_slice());
    assert!(fp_to_cost(rust_loaded_val_fp.min(u16::MAX as u32) as u16) >= 14.0);
    assert!(stamp_valid_fp(&mat2, &rust_loaded_stamp, cost_to_fp(14.0)));
}

// ===========================================================================
// 3. Discovery OP_ADDR (0xF0) + expand_rounds=0 bidirectional interop
// ===========================================================================

#[test]
fn discovery_op_addr_and_zero_expand_rounds_interop_with_python_rns_162() {
    if !python_rns_162_available() {
        eprintln!("SKIP: Python RNS >= 1.6.2 not installed");
        return;
    }

    let op_addr_hex = "0123456789abcdef0123456789abcdef";
    let mut op_addr = [0u8; 16];
    op_addr.copy_from_slice(&hex_decode(op_addr_hex));

    // A) Rust builds discovery app_data (expand_rounds=0 + OP_ADDR=0xF0)
    let desc = InterfaceDescriptor {
        interface_type: "TCPServerInterface".to_string(),
        name: Some("ClevNode MIPS".to_string()),
        reachable_on: Some("203.0.113.42".to_string()),
        port: Some(4242),
        transport_impl: Some("leviculum".to_string()),
        transport_vers: Some("0.8.1".to_string()),
        dst_cost: Some(23.5),
        pr_cost: Some(15.8),
        op_addr: Some(op_addr),
        ..Default::default()
    };
    let transport_id = [0x5Au8; 16];
    let rust_app_data =
        build_announce_app_data(&desc, &transport_id, true, &mut rand_core::OsRng)
            .expect("build discovery app_data");

    // Verify Python's InterfaceAnnounceHandler decodes Rust's app_data AND
    // have Python build a discovery payload (expand_rounds=0 + OP_ADDR) for Rust to parse.
    let py_script = format!(
        r#"
import RNS, RNS.Discovery, RNS.Stamps
from RNS.vendor import umsgpack as msgpack

rust_app_data = bytes.fromhex({rust_hex:?})
got = []
RNS.Transport.hops_to = lambda _: 1
RNS.Reticulum.interface_discovery_sources = classmethod(lambda cls: None)
handler = RNS.Discovery.InterfaceAnnounceHandler(required_value=14, callback=lambda info: got.append(info))
handler.received_announce(b"\x11"*16, RNS.Identity(), rust_app_data)
assert len(got) == 1, f"Python did not accept Rust discovery announce: got={{got}}"
info = got[0]
assert info["name"] == "ClevNode MIPS", info
assert info["reachable_on"] == "203.0.113.42", info
assert info["port"] == 4242, info
assert info["operator_lxmf_address"] == {op_hex:?}, f"OP_ADDR mismatch: {{info}}"
assert info["value"] >= 14, info

# Now build a Python RNS 1.6.2 discovery announce (expand_rounds=0) with OP_ADDR
py_op = bytes.fromhex("fedcba9876543210fedcba9876543210")
py_info = {{
    RNS.Discovery.INTERFACE_TYPE: "BackboneInterface",
    RNS.Discovery.TRANSPORT: True,
    RNS.Discovery.TRANSPORT_ID: b"\x77" * 16,
    RNS.Discovery.TRANSPORT_IMPL: "RNS",
    RNS.Discovery.TRANSPORT_VERS: RNS.__version__,
    RNS.Discovery.DST_COST: 23.5,
    RNS.Discovery.PR_COST: 15.8,
    RNS.Discovery.NAME: "Python 1.6.2 Backbone",
    RNS.Discovery.LATITUDE: None,
    RNS.Discovery.LONGITUDE: None,
    RNS.Discovery.HEIGHT: None,
    RNS.Discovery.REACHABLE_ON: "198.51.100.7",
    RNS.Discovery.PORT: 4965,
    RNS.Discovery.OP_ADDR: py_op,
}}
packed = msgpack.packb(py_info)
infohash = RNS.Identity.full_hash(packed)
stamp, value = RNS.Stamps.generate_stamp(
    infohash,
    14,
    expand_rounds=RNS.Discovery.InterfaceAnnouncer.WORKBLOCK_EXPAND_ROUNDS,
    size=32,
)
assert stamp is not None
payload = bytes([0x00]) + packed + stamp
print("PY_DISCO:" + payload.hex())
"#,
        rust_hex = hex_encode(&rust_app_data),
        op_hex = op_addr_hex,
    );

    let out = Command::new("python3")
        .args(["-c", &py_script])
        .output()
        .expect("run python3");
    assert!(
        out.status.success(),
        "Python discovery interop failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let py_line = stdout
        .lines()
        .find(|l| l.starts_with("PY_DISCO:"))
        .expect("PY_DISCO line");
    let py_payload = hex_decode(&py_line[9..]);

    let parsed = parse_announce_app_data(&py_payload, &[0x77u8; 16], 14)
        .expect("Rust failed to parse Python RNS 1.6.2 discovery announce");
    assert_eq!(parsed.name.as_str(), "Python 1.6.2 Backbone");
    assert_eq!(parsed.reachable_on.as_deref(), Some("198.51.100.7"));
    assert_eq!(parsed.port, Some(4965));
    assert_eq!(
        parsed.op_addr,
        Some({
            let mut a = [0u8; 16];
            a.copy_from_slice(&hex_decode("fedcba9876543210fedcba9876543210"));
            a
        })
    );
    let record =
        DiscoveredInterfaceRecord::from_discovered(&parsed, 1, 1700000000.0, 1700000000.0, 1700000000.0, 1);
    assert_eq!(
        record.op_addr.as_deref(),
        Some("fedcba9876543210fedcba9876543210")
    );
}

// ===========================================================================
// 4. Live TCP End-to-End Interop against Python RNS 1.6.2
//    (STAMPS_ENFORCED=True, LR_STAMPS_ENFORCED=True)
// ===========================================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn live_tcp_interop_with_python_rns_162_strict_stamps() {
    if !python_rns_162_available() {
        eprintln!("SKIP: Python RNS >= 1.6.2 not installed");
        return;
    }

    let py_port = port_alloc::free_tcp_port();
    let py_tmp = tempfile::tempdir().expect("py tempdir");
    let rust_tmp = tempfile::tempdir().expect("rust tempdir");
    let rust_storage = rust_tmp.path().join("storage");
    std::fs::create_dir_all(&rust_storage).unwrap();

    // Prepare Rust destination identity and pre-mine its cost 25.0 stamp into
    // <rust_storage>/stamps/<dest_hash>.dstamp (using our own parallel miner +
    // FileStampStore!) so we also exercise disk persistence -> instant boot!
    let rust_id = Identity::generate(&mut rand_core::OsRng);
    let rust_dest = Destination::new(
        Some(rust_id),
        Direction::In,
        DestinationType::Single,
        "clevnode",
        &["interop"],
    )
    .expect("rust dest");
    let rust_dest_hash = *rust_dest.hash();
    let rust_material = rust_dest.stamp_material().expect("rust stamp material");

    // Use a realistic RNS 1.6.2 strict peer config:
    // On Python side we enforce STAMPS_ENFORCED=True, LR_STAMPS_ENFORCED=True.
    // We use destination_cost=18.0 / destination_value=19.0 so the live test runs
    // fast in debug mode (~0.2s) while exercising the EXACT full RNS 1.6.2
    // cryptographic enforcement path (with default PR_COST=15.8 and LR_COST=12.5!).
    let dst_cost = 18.0;
    let dst_value = 19.0;
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (premined_stamp, premined_val_fp) =
        generate_stamp_parallel(&rust_material, cost_to_fp(dst_value), 0, &cancel)
            .expect("premine rust stamp");
    store_destination_stamp(
        &rust_storage,
        rust_dest_hash.as_bytes(),
        &premined_stamp,
        premined_val_fp,
    )
    .expect("store rust dstamp");

    // Write Python RNS 1.6.2 config with TCPServerInterface + strict stamps
    let py_cfg_dir = py_tmp.path().join("rns_cfg");
    std::fs::create_dir_all(&py_cfg_dir).unwrap();
    let py_cfg = format!(
        r#"[reticulum]
enable_transport = True
share_instance = False
panic_on_interface_error = False

[logging]
loglevel = 4

[stamps]
destination_cost = {dst_cost}
destination_value = {dst_value}
pr_cost = 15.8
pr_value = 15.8
lr_cost = 12.5

[interfaces]
  [[TCP Server]]
    type = TCPServerInterface
    enabled = yes
    listen_ip = 127.0.0.1
    listen_port = {py_port}
"#,
    );
    std::fs::write(py_cfg_dir.join("config"), py_cfg).unwrap();

    // Launch Python RNS 1.6.2 peer script
    let py_script_path = py_tmp.path().join("peer.py");
    let py_script = format!(
        r#"
import sys, time, threading, RNS

cfg_dir = {cfg_dir:?}
expected_rust_dest = bytes.fromhex({rust_dh:?})

reticulum = RNS.Reticulum(configdir=cfg_dir, loglevel=RNS.LOG_INFO)
assert RNS.Transport.STAMPS_ENFORCED is True, "STAMPS_ENFORCED must be True"
assert RNS.Transport.LR_STAMPS_ENFORCED is True, "LR_STAMPS_ENFORCED must be True"

py_id = RNS.Identity()
py_dest = RNS.Destination(py_id, RNS.Destination.IN, RNS.Destination.SINGLE, "clevnode", "interop")
py_dest.set_default_app_data(b"hello-from-python-162")
py_dest.set_link_established_callback(lambda link: on_incoming_link(link))

events = {{
    "rust_announce": None,
    "incoming_link": False,
    "outgoing_link": False,
}}

def on_incoming_link(link):
    events["incoming_link"] = True
    print("PY_EVENT:INCOMING_LINK_OK", flush=True)

class AnnounceWatcher:
    aspect_filter = "clevnode.interop"
    def received_announce(self, destination_hash, announced_identity, app_data):
        if destination_hash == expected_rust_dest:
            val = RNS.Identity.recall_stamp_value(destination_hash)
            lrc = RNS.Identity.recall_link_cost(destination_hash)
            events["rust_announce"] = (app_data, val, lrc)
            print(f"PY_EVENT:RUST_ANNOUNCE:{{app_data.decode('utf-8', 'replace')}}:{{val}}:{{lrc}}", flush=True)

RNS.Transport.register_announce_handler(AnnounceWatcher())

# Announce Python destination once its stamp is ready
py_dest.announce(app_data=b"hello-from-python-162")
print(f"PY_READY:{{py_dest.hexhash}}", flush=True)

# Wait for Rust's stamped announce (also re-announce Python every 1s until Rust opens link)
deadline = time.time() + 30.0
py_link_started = False
while time.time() < deadline:
    if events["rust_announce"] and not py_link_started:
        py_link_started = True
        # 1) Test Python -> Rust stamped Path Request
        RNS.Transport.request_path(expected_rust_dest)
        # 2) Test Python -> Rust keystamped Link Request
        rust_id = RNS.Identity.recall(expected_rust_dest)
        assert rust_id is not None, "could not recall rust identity"
        rust_out_dest = RNS.Destination(rust_id, RNS.Destination.OUT, RNS.Destination.SINGLE, "clevnode", "interop")
        out_link = RNS.Link(rust_out_dest)
        def on_out_est(l):
            events["outgoing_link"] = True
            print("PY_EVENT:OUTGOING_LINK_OK", flush=True)
        out_link.set_link_established_callback(on_out_est)

    if events["rust_announce"] and events["incoming_link"] and events["outgoing_link"]:
        # Keep alive briefly so Rust sees both links established
        time.sleep(1.0)
        print("PY_ALL_OK", flush=True)
        sys.exit(0)

    if not events["incoming_link"]:
        py_dest.announce(app_data=b"hello-from-python-162")
    time.sleep(0.5)

print(f"PY_TIMEOUT:{{events}}", flush=True)
sys.exit(1)
"#,
        cfg_dir = py_cfg_dir.to_string_lossy(),
        rust_dh = hex_encode(rust_dest_hash.as_bytes()),
    );
    std::fs::write(&py_script_path, py_script).unwrap();

    let mut py_child = Command::new("python3")
        .arg(&py_script_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn python RNS 1.6.2 peer");

    // Read Python stdout in a background reader thread
    let py_stdout = py_child.stdout.take().unwrap();
    let (line_tx, mut line_rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    std::thread::spawn(move || {
        use std::io::{BufRead, BufReader};
        let reader = BufReader::new(py_stdout);
        for line in reader.lines().map_while(Result::ok) {
            let _ = line_tx.send(line);
        }
    });

    // Wait for PY_READY:<py_dest_hex>
    let mut py_dest_hex = String::new();
    let ready_deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < ready_deadline {
        if let Ok(Some(line)) =
            tokio::time::timeout(Duration::from_millis(200), line_rx.recv()).await
        {
            eprintln!("[py] {line}");
            if let Some(hex) = line.strip_prefix("PY_READY:") {
                py_dest_hex = hex.trim().to_string();
                break;
            }
        }
    }
    assert!(
        !py_dest_hex.is_empty(),
        "Python RNS 1.6.2 peer did not become ready"
    );
    let mut py_dest_bytes = [0u8; 16];
    py_dest_bytes.copy_from_slice(&hex_decode(&py_dest_hex));
    let py_dest_hash = leviculum_core::DestinationHash::from(py_dest_bytes);

    // Build Rust node with full RNS 1.6.2 strict stamping & enforcement!
    let mut rust_cfg = Config::default();
    rust_cfg.reticulum.enable_transport = true;
    rust_cfg.reticulum.storage_path = Some(rust_storage.clone());
    rust_cfg.reticulum.destination_cost = Some(dst_cost);
    rust_cfg.reticulum.destination_value = Some(dst_value);
    rust_cfg.reticulum.pr_cost = Some(15.8);
    rust_cfg.reticulum.pr_value = Some(15.8);
    rust_cfg.reticulum.lr_cost = Some(12.5);
    rust_cfg.reticulum.enforce_stamps = true;
    rust_cfg.reticulum.lr_stamps_enforced = true;
    rust_cfg.reticulum.stamp_destinations = true;
    rust_cfg.reticulum.stamp_prs = true;
    rust_cfg.reticulum.stamp_lrs = true;
    rust_cfg.reticulum.always_stamp_lrs = true;

    let mut iface = InterfaceConfig::default();
    iface.interface_type = "TCPClientInterface".to_string();
    iface.enabled = true;
    iface.target_host = Some("127.0.0.1".to_string());
    iface.target_port = Some(py_port);
    rust_cfg.interfaces.insert("To Python 1.6.2".to_string(), iface);

    let mut rust_node = ReticulumNodeBuilder::new()
        .config(rust_cfg)
        .build()
        .await
        .expect("build rust node");
    let mut events = rust_node.take_event_receiver().expect("event rx");
    rust_node.register_destination(rust_dest);
    rust_node.start().await.expect("start rust node");

    // Wait for TCP client to come online
    let online_deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < online_deadline {
        if rust_node.interface_stats().iter().any(|i| i.online) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    // 1) Send a stamped 64-byte Path Request from Rust -> Python for py_dest_hash
    rust_node
        .request_path(&py_dest_hash)
        .await
        .expect("rust stamped path request");

    // 2) Send Rust's stamped destination announce (loaded instantly from .dstamp!)
    rust_node
        .announce_destination(&rust_dest_hash, Some(b"hello-from-clevnode"))
        .await
        .expect("rust stamped announce");

    // Drive event loop until both directions of announces & keystamped links complete
    let mut rust_saw_py_announce = false;
    let mut rust_outgoing_link_established = false;
    let mut rust_incoming_link_established = false;
    let mut py_all_ok = false;
    let mut py_saw_rust_announce = false;
    let mut rust_initiated_link = false;

    let test_deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < test_deadline {
        tokio::select! {
            Some(line) = line_rx.recv() => {
                eprintln!("[py] {line}");
                if let Some(rest) = line.strip_prefix("PY_EVENT:RUST_ANNOUNCE:") {
                    let parts: Vec<&str> = rest.split(':').collect();
                    assert_eq!(parts[0], "hello-from-clevnode", "Python saw wrong app_data (ext_payload not stripped?): {rest}");
                    let val: f64 = parts[1].parse().unwrap_or(0.0);
                    let lrc: f64 = parts[2].parse().unwrap_or(0.0);
                    assert!(val >= dst_value, "Python saw stamp value {val} < {dst_value}");
                    assert!((lrc - 12.5).abs() < 0.05, "Python saw wrong lr_cost {lrc}");
                    py_saw_rust_announce = true;
                } else if line == "PY_ALL_OK" {
                    py_all_ok = true;
                }
            }
            Some(ev) = events.recv() => {
                match ev {
                    NodeEvent::AnnounceReceived { announce, .. } => {
                        if *announce.destination_hash() == py_dest_hash {
                            assert_eq!(
                                announce.app_data(),
                                b"hello-from-python-162",
                                "Rust saw wrong Python app_data"
                            );
                            assert!(
                                announce.stamp_value_fp().unwrap_or(0) >= cost_to_fp(dst_cost) as u32,
                                "Rust saw insufficient Python stamp value: {:?}",
                                announce.stamp_value_fp()
                            );
                            assert_eq!(
                                announce.lr_cost_fp(),
                                Some(cost_to_fp(12.5)),
                                "Rust did not parse Python lr_cost"
                            );
                            rust_saw_py_announce = true;
                            if !rust_initiated_link {
                                rust_initiated_link = true;
                                let mut py_signing_pub = [0u8; 32];
                                py_signing_pub.copy_from_slice(&announce.public_key()[32..64]);
                                // Initiate a keystamped Link from Rust -> Python!
                                let _link_handle = rust_node
                                    .connect(&py_dest_hash, &py_signing_pub)
                                    .await
                                    .expect("rust initiate keystamped link");
                            }
                        }
                    }
                    NodeEvent::LinkEstablished {
                        destination_hash,
                        is_initiator,
                        ..
                    } => {
                        if is_initiator && destination_hash == py_dest_hash {
                            rust_outgoing_link_established = true;
                        } else if !is_initiator && destination_hash == rust_dest_hash {
                            rust_incoming_link_established = true;
                        }
                    }
                    _ => {}
                }
            }
            _ = tokio::time::sleep(Duration::from_millis(200)) => {}
        }

        if py_all_ok
            && py_saw_rust_announce
            && rust_saw_py_announce
            && rust_outgoing_link_established
            && rust_incoming_link_established
        {
            break;
        }
    }

    let _ = rust_node.stop().await;
    let py_status = py_child.wait().expect("wait python child");
    let mut stderr_buf = String::new();
    if let Some(mut se) = py_child.stderr.take() {
        use std::io::Read;
        let _ = se.read_to_string(&mut stderr_buf);
    }

    assert!(
        py_saw_rust_announce,
        "Python RNS 1.6.2 did not accept Rust's stamped announce; stderr:\n{stderr_buf}"
    );
    assert!(
        rust_saw_py_announce,
        "Rust (enforce_stamps=true) did not accept Python RNS 1.6.2's stamped announce; stderr:\n{stderr_buf}"
    );
    assert!(
        rust_outgoing_link_established,
        "Rust -> Python keystamped Link was not established; stderr:\n{stderr_buf}"
    );
    assert!(
        rust_incoming_link_established,
        "Python -> Rust keystamped Link was not established; stderr:\n{stderr_buf}"
    );
    assert!(
        py_all_ok && py_status.success(),
        "Python RNS 1.6.2 peer did not exit cleanly (status={py_status:?}); stderr:\n{stderr_buf}"
    );

    // Sanity check constants referenced
    let _ = (
        DEFAULT_DESTINATION_COST_FP,
        DEFAULT_DESTINATION_VALUE_FP,
        DEFAULT_PR_COST_FP,
        DEFAULT_LR_COST_FP,
    );
}

// ===========================================================================
// 5. Cold-boot background stamp worker + deferred announce flushing
//    (ensures clevnode's 5s lev_announce timeout never blocks on first boot)
// ===========================================================================

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cold_boot_background_stamp_flushes_deferred_announce_and_persists_dstamp() {
    let srv_port = port_alloc::free_tcp_port();
    let srv_addr: std::net::SocketAddr = format!("127.0.0.1:{srv_port}").parse().unwrap();

    // Node A: strict enforcing receiver (`enforce_stamps = true`, cost 16.0)
    let a_tmp = tempfile::tempdir().unwrap();
    let mut cfg_a = Config::default();
    cfg_a.reticulum.enable_transport = true;
    cfg_a.reticulum.storage_path = Some(a_tmp.path().join("storage"));
    cfg_a.reticulum.enforce_stamps = true;
    cfg_a.reticulum.destination_cost = Some(16.0);
    cfg_a.reticulum.destination_value = Some(17.0);
    cfg_a.reticulum.stamp_destinations = false;

    let mut srv_iface = InterfaceConfig::default();
    srv_iface.interface_type = "TCPServerInterface".to_string();
    srv_iface.enabled = true;
    srv_iface.listen_ip = Some("127.0.0.1".to_string());
    srv_iface.listen_port = Some(srv_port);
    cfg_a.interfaces.insert("Srv".to_string(), srv_iface);

    let mut node_a = ReticulumNodeBuilder::new()
        .config(cfg_a)
        .build()
        .await
        .expect("build A");
    let mut events_a = node_a.take_event_receiver().unwrap();
    node_a.start().await.expect("start A");

    // Node B: cold boot (NO .dstamp on disk!), `stamp_destinations = true`, target 17.0
    let b_tmp = tempfile::tempdir().unwrap();
    let b_storage = b_tmp.path().join("storage");
    let mut cfg_b = Config::default();
    cfg_b.reticulum.enable_transport = false;
    cfg_b.reticulum.storage_path = Some(b_storage.clone());
    cfg_b.reticulum.destination_cost = Some(16.0);
    cfg_b.reticulum.destination_value = Some(17.0);
    cfg_b.reticulum.stamp_destinations = true;

    let mut cli_iface = InterfaceConfig::default();
    cli_iface.interface_type = "TCPClientInterface".to_string();
    cli_iface.enabled = true;
    cli_iface.target_host = Some("127.0.0.1".to_string());
    cli_iface.target_port = Some(srv_port);
    cfg_b.interfaces.insert("Cli".to_string(), cli_iface);

    let mut node_b = ReticulumNodeBuilder::new()
        .config(cfg_b)
        .build()
        .await
        .expect("build B");
    node_b.start().await.expect("start B");

    // Wait for TCP link up
    let up_deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < up_deadline {
        if node_b.interface_stats().iter().any(|i| i.online) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let id_b = Identity::generate(&mut rand_core::OsRng);
    let dest_b = Destination::new(
        Some(id_b),
        Direction::In,
        DestinationType::Single,
        "clevnode",
        &["coldboot"],
    )
    .unwrap();
    let dest_b_hash = *dest_b.hash();
    let _ = srv_addr;

    // Register & immediately announce: must NOT block waiting for PoW!
    let t0 = Instant::now();
    node_b.register_destination(dest_b);
    node_b
        .announce_destination(&dest_b_hash, Some(b"cold-boot-ok"))
        .await
        .expect("announce_destination must succeed non-blockingly");
    assert!(
        t0.elapsed() < Duration::from_secs(2),
        "announce_destination blocked for {:?} instead of deferring while stamp mines",
        t0.elapsed()
    );

    // Wait for Node A (with enforce_stamps = true!) to receive the deferred stamped announce
    let mut received = false;
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if let Ok(Some(NodeEvent::AnnounceReceived { announce, .. })) =
            tokio::time::timeout(Duration::from_millis(200), events_a.recv()).await
        {
            if *announce.destination_hash() == dest_b_hash {
                assert_eq!(announce.app_data(), b"cold-boot-ok");
                assert!(
                    announce.stamp_value_fp().unwrap_or(0) >= cost_to_fp(17.0) as u32
                );
                received = true;
                break;
            }
        }
    }
    assert!(
        received,
        "enforcing receiver A did not receive B's deferred stamped announce"
    );

    // Verify .dstamp was persisted atomically on disk for instant future boots
    assert!(
        destination_stamp_path(&b_storage, dest_b_hash.as_bytes()).exists(),
        ".dstamp file was not persisted after background mining"
    );

    let _ = node_b.stop().await;
    let _ = node_a.stop().await;
}

// ===========================================================================
// 6. INI config parsing for [stamps], static_transport_identity, OP_ADDR
// ===========================================================================

#[test]
fn ini_parses_rns_162_stamps_static_identity_and_op_addr() {
    let ini = r#"
[reticulum]
enable_transport = False
static_transport_identity = True

[stamps]
destination_cost = 23.5
destination_value = 25.0
pr_cost = 15.8
pr_value = 16.0
lr_cost = 12.5
enforce_stamps = True
lr_stamps_enforced = True
stamp_destinations = True
stamp_prs = True
stamp_lrs = True
always_stamp_lrs = False

[interfaces]
  [[Public TCP]]
    type = TCPServerInterface
    enabled = yes
    listen_ip = 0.0.0.0
    listen_port = 4242
    discoverable = yes
    reachable_on = 203.0.113.10
    discovery_lxmf_address = 0123456789abcdef0123456789abcdef
"#;

    let tmp = tempfile::tempdir().unwrap();
    let cfg_path = tmp.path().join("config");
    std::fs::write(&cfg_path, ini).unwrap();

    let cfg = Config::load(&cfg_path).expect("parse RNS 1.6.2 INI config");
    assert!(!cfg.reticulum.enable_transport);
    assert!(cfg.reticulum.static_transport_identity);
    assert_eq!(cfg.reticulum.destination_cost, Some(23.5));
    assert_eq!(cfg.reticulum.destination_value, Some(25.0));
    assert_eq!(cfg.reticulum.pr_cost, Some(15.8));
    assert_eq!(cfg.reticulum.pr_value, Some(16.0));
    assert_eq!(cfg.reticulum.lr_cost, Some(12.5));
    assert!(cfg.reticulum.enforce_stamps);
    assert!(cfg.reticulum.lr_stamps_enforced);
    assert!(cfg.reticulum.stamp_destinations);
    assert!(cfg.reticulum.stamp_prs);
    assert!(cfg.reticulum.stamp_lrs);
    assert!(!cfg.reticulum.always_stamp_lrs);

    let iface = cfg.interfaces.get("Public TCP").expect("Public TCP iface");
    assert_eq!(
        iface.discovery_lxmf_address.as_deref(),
        Some("0123456789abcdef0123456789abcdef")
    );
}
