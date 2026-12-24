<sub>*I'm d̶o̶n̶e̶ not even playing the game by rules I can't win at.*</sub> 

<br>
<br>

<p align="center">
  <strong>High-performance standalone Reticulum node & NomadNet server for embedded Linux devices, routers, SBCs, and servers</strong>
</p>

---

<p align="center">
  <a href="#english"><img src="https://img.shields.io/badge/English-available-blue?style=for-the-badge" alt="English"></a>
  <a href="#ukrainian"><img src="https://img.shields.io/badge/Українська-доступно-yellow?style=for-the-badge" alt="Українська"></a>
  <a href="#russian"><img src="https://img.shields.io/badge/Русский-доступно-red?style=for-the-badge" alt="Русский"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-AGPL--3.0--or--later-green?style=flat-square" alt="License">
  <img src="https://img.shields.io/badge/platform-MIPS%20|%20ARM%20|%20x86-orange?style=flat-square" alt="Platform">
  <img src="https://img.shields.io/badge/RAM-3.7_MB_start_/_18.5_--_22.0_MB_load_snapshot-brightgreen?style=flat-square" alt="RAM">
  <img src="https://img.shields.io/badge/binary-1.32_--_2.44_MiB-blue?style=flat-square" alt="Binary">
  <img src="https://img.shields.io/badge/uptime-N+_hours_snapshot-brightgreen?style=flat-square" alt="Uptime">
</p>

---

<a id="english"></a>

`clevnode` is an optimized standalone hybrid monolith (pure C + static Rust library) designed for continuous 24/7 operation as a gateway and transit router of the Reticulum network, as well as a lightweight NomadNet (Micron) page server on resource-constrained embedded routers, single-board computers (SBCs), and Linux servers (MIPS, MIPSEL, ARMv7, ARM64, x86_64, i686).

<table align="center">
  <tr>
    <td valign="middle">
      <img src="https://github.com/user-attachments/assets/68f675a5-60c2-457f-89ec-b89c8f65ff65" alt="clevnode_logo" width="118" height="118">
    </td>
    <td valign="middle">
      <h1>- clevnode -</h1>
    </td>
  </tr>
</table>

**Etymology:** **C-Lev-Node** = **C** (high-performance C wrapper) + **Lev**iculum (network stack) + **Node** (standalone node). Additional wordplay: **Clever Node**.

#### Supported Features in the Current Codebase:
- **Full Reticulum Stack:** Packet routing, link establishment (Links), announces, and path building.
- **RNS 1.6.2 (RMAP v5.0) Stamps & Discovery:** Q8.8 proof-of-work stamps for destination announces, 64-byte path requests, and link-request keystamps, persistent `.dstamp` cache, and interface discovery.
- **Asynchronous Rust Core (`leviculum`):** Cross-compiled with static `musl libc`, featuring dedicated low-level optimizations for 32-bit embedded architectures without an FPU (`-msoft-float`), as well as full native support for modern ARM and x86 systems.
- **C Monolith (`clevnode.c`):** Asynchronous worker, task queue for request processing, and a 16-slot `mtime`-validated LRU page cache (`index.mu` warmed at startup).
- **Traffic Transports:** Operates as a transit node and gateway (including optional I2P transport via a local SAM v3 bridge, default `127.0.0.1:7656`, overridable with `I2P_SAM_ADDRESS`).
- **NomadNet / Micron:** Serves lightweight pages (requests for `/page/index.mu`) with automatic fallback to multi-part Resource transfers when the page size exceeds the packet MTU.

---

### 1. Origin, Authorship, and License

The project is distributed under the terms of the **AGPL-3.0-or-later** license (GNU Affero General Public License v3 or any later version).

* **Base parent project:** [Leviculum](https://codeberg.org/Lew_Palm/leviculum)
* **Original core author:** Lew Palm
* **Source commit of the parent repository:** `808908b12b802e76e08b4a9067137061087a0d05` (Sept 10, 2026)
* **Author of the architectural adaptation and C monolith:** Ivan Svarkovsky ([ivansvarkovsky@gmail.com](mailto:ivansvarkovsky@gmail.com))

> **Note on source code compatibility:**
> Significant architectural changes, optimizations, and patches have been introduced into the original `leviculum` codebase to make it run on 32-bit embedded MIPS processors without an FPU. As a result, **the core source code is no longer backward compatible with the current master branch of the Leviculum repository**. The modified Rust core sources are shipped directly as part of this repository (the `leviculum/` directory) together with the C wrapper `clevnode.c` and build scripts.
>
> **Latest Updates in Source Code:**  
> The most recent, cutting-edge fixes, memory optimizations, and stability patches are maintained directly in the repository source tree (`main` branch). Pre-compiled binaries in GitHub Releases represent stable milestones and may lag behind the continuous development branch. For the freshest improvements and targeted hardware tuning, compiling directly from source via `./build_mips_be.sh` is recommended.

---

### 2. Real Resource Consumption Figures & Long-Term Telemetry

Historical snapshot note: All memory and CPU figures below were measured on 2026-09-28 (v0.1.2-era build) on a physical **ASUS RT-AC57U V3** router (Qualcomm Atheros QCA9563 SoC, 32-bit MIPS 74Kc 775 MHz, 128 MB RAM, OpenWrt ath79, Linux kernel 3.4.103-rt119) operating 24/7 under sustained multi-peer Reticulum, clearnet, and I2P traffic with 5,000 active network identities and 18,000+ deduplication hashes. They have not been re-measured on v0.1.3. The executable size row reflects the actual v0.1.3 release assets.

#### Long-Term Stability Telemetry (Historical Snapshot, 2026-09-28):
* **Process Uptime:** 198,000 seconds (over 55.0 hours of uninterrupted execution).
* **System Uptime:** 200,000 seconds (~55.6 hours).
* **Average CPU Utilization:** **~22.83%** under regular mesh packet forwarding, background I2P SAM sessions, and live NomadNet resource requests. Zero CPU lockups or runaway threads.
* **Reliability:** Confirmed absence of memory leaks, zero Out-of-Memory (OOM) kills, zero `SIGBUS` exceptions, and zero Rust runtime panics.

| Metric | Measured Value | Description |
|:---|:---|:---|
| **Exact Executable Size (v0.1.3)** | **1.32&nbsp;&#8209;&nbsp;2.44&nbsp;MiB** | Static `musl libc` binaries by architecture (range across all 6 targets; exact per-architecture sizes below) |
| **VmRSS (Cold Start)** | **3.7&nbsp;MB** | Measured right after network initialization |
| **VmRSS (Under Continuous 24/7 Load)** | **18.5&nbsp;&#8209;&nbsp;22.0&nbsp;MB** | Stabilized resident memory under 20-30 peers and 5,000 destinations |
| **VmSize / VSZ (Virtual Memory)** | **19.8&nbsp;&#8209;&nbsp;25.0&nbsp;MB** | Total virtual memory address space (reduced from 33.2 MB) |
| **VmPeak (Peak Memory Spike)** | **27.5&nbsp;&#8209;&nbsp;30.0&nbsp;MB** | Peak memory during periodic 15-min database flushes (reduced from 47.8 MB) |
| **VmSwap (Swap File Usage)** | **0&nbsp;&#8209;&nbsp;3.5&nbsp;MB** | Minimal paging under continuous multi-peer mesh routing |

Exact v0.1.3 release executable sizes: `aarch64` 1,385,528 B (1.32 MiB); `armv7` 1,582,700 B (1.51 MiB); `i686` 1,776,304 B (1.69 MiB); `x86_64` 1,874,384 B (1.79 MiB); `mipsel` 2,554,252 B (2.44 MiB); `mips` 2,556,856 B (2.44 MiB).

#### Operating System Thread Distribution:
The system maintains **3 active threads** (plus transient background DNS resolver tasks):
1. **Main thread (C):** Runtime environment initialization, interface registry, and the non-blocking Reticulum event dispatch loop (`Event Loop`).
2. **Worker thread (C, `pthread`):** Asynchronous response dispatch and per-link pending resource queue management via a task queue (page lookup and MessagePack packaging occur in the main loop; stack bounded to 128 KB).
3. **Unified Tokio runtime worker thread (Rust core, `reticulum-node`):** Single cooperatively scheduled worker for all network I/O, timers, announce propagation, optional I2P SAM sessions, and FFI event bridging (stack bounded to 128 KB).

#### Live Global Network Topology Map:
Real-time geographic visualization of mesh nodes and links discovered by this router is available at:
* **Interactive Live Map:** [https://reticulum-topology-map.ivansvarkovsky.workers.dev/](https://reticulum-topology-map.ivansvarkovsky.workers.dev/)

> **Note on Architecture & Scope:**  
> The interactive web map demonstrates live telemetry gathered by the running node. The external telemetry parser script and Cloudflare Worker infrastructure are custom, individual tools and are **not distributed or included as part of this core repository**.

---

### 3. Minimal Deployment Package & Storage Footprint

Running `clevnode` permanently and autonomously on a home router requires only **3 elements**:

1. **`clevnode` binary:** The statically linked executable.
2. **`.reticulum` directory:** Located in the same directory as the executable, containing `config`.
3. **Init startup script:** (e.g. `/opt/etc/init.d/S90clevnode` under Entware) for automatic background launch on router boot.

> **Storage Requirement:**  
> During prolonged operation (months of mesh uptime, route caching, and dedup lists), the node and its runtime state require **at least 15 MB of free storage space** on the USB drive or router flash memory.

> **Directory Naming on Deployment:**  
> The build script `build_mips_be.sh` produces a default configuration in `clevnode/reticulum/config` for local repository convenience. When copying files to the router (e.g. into `/tmp/mnt/sda1/home/lblogd/`), this directory must be renamed to **`.reticulum`** (with a leading dot). This matches the binary's runtime lookup and keeps the working directory clean.

---

### 4. Architectural Concept

```text
┌────────────────────────────────────────────────────────┐
│               C Wrapper (clevnode.c)                   │
│  - Process isolation & setsid() system call            │
│  - Mutex-guarded task queue (pthread worker)           │
│  - 16-slot LRU page cache (mtime-validated MsgPack)    │
│  - Request-to-Resource association mapping             │
└───────────────────────────┬────────────────────────────┘
                            │ FFI Boundary (leviculum.h)
┌───────────────────────────▼────────────────────────────┐
│              Rust Core (libleviculum.a)                │
│  - Full Reticulum network stack (Packet, Link, Route)  │
│  - Tokio asynchronous runtime (-Zbuild-std)            │
│  - Cryptography: Curve25519, Ed25519, AES-128          │
│  - Static linking against musl libc (+soft-float)      │
└────────────────────────────────────────────────────────┘
```

---

### 5. Key System Optimizations

1. **Removal of Bluetooth (BLE) and D-Bus:**  
   `bluer` and `dbus` dependencies are disabled in `Cargo.toml`. The `ble` module in `interfaces/mod.rs` is excluded using `#[cfg(any())]`. Saves ~6.6 MB RAM and eliminates three idle background threads.
2. **Exclusion of Serial, RNode, and KISS:**  
   `tokio-serial` is disabled in `Cargo.toml`. A lightweight mock module `tokio_serial.rs` satisfies type references in the interface driver.
3. **RAM Log Buffer Capping:**  
   A ring buffer capped at **1000 lines** per active descriptor was implemented in `event_log.rs`. When full, older lines are evicted via `buf.remove(0)`.
4. **Modular Feature Flags in Cargo:**  
   `clap`, `serde-pickle`, and `toml` are set to optional. Configured flags: `cli`, `rpc`, and `toml-config` (disabled by default; only compression remains active). The INI parser remains fully intact.
5. **Safe RPC Dummy Stub (`remote_mgmt_dummy.rs`):**  
   The original `remote_mgmt.rs` is gated behind `#[cfg(feature = "rpc")]`. The fallback `remote_mgmt_dummy.rs` returns `None` for remote management queries without triggering panics.
6. **Zero-Overhead Traffic Counters (`CounterAtomic`):**  
   Atomic hardware bus locks on 32-bit MIPS are avoided by replacing interface byte counters with no-op dummy structures when RPC is disabled.  
   *Implementation detail:* Only physical interface breakdown counters (`lev_interface_stats_t`) are zeroed. Global node-wide transport counters (`lev_transport_stats`) and link metrics (`lev_link_stats`) remain active inside the Rust core.
7. **Process Daemonization & Signal Tracking:**  
   The binary issues `setsid()` at startup, detaching from the controlling terminal. A `sigaction` (`SA_SIGINFO`) handler is registered for `SIGTERM`; it logs the signal alongside the sender's process ID (PID) and UID and requests shutdown. `SIGINT` and `SIGPIPE` are ignored (`SIG_IGN`) to prevent accidental TTY interruption and dropped-peer write failures.
8. **Asynchronous Background DNS Resolution & Unconditional Boot:**  
   - *Problem:* Synchronous DNS resolution (`to_socket_addrs()`) during interface startup (`build_client` / `driver/mod.rs`) caused the daemon to abort with `configuration error (-6)` if any remote peer (e.g. `rns.wdgwars.pl` or DDNS hosts) failed to resolve at boot or if WAN networking was not yet ready.  
   - *Solution:* Hostname resolution was removed from the synchronous startup path and moved inside the background asynchronous reconnect loop (`tcp_client_reconnect_loop` using `tokio::net::lookup_host`).  
   - *Benefits:*  
     - **Unconditional startup:** The node always boots reliably, bringing up local Wi-Fi, I2P, and working TCP interfaces even with no internet access.  
     - **Dynamic background reconnect:** Unresolved interfaces retry using `reconnect_interval` (default 5 s for the first 3 attempts, then exponential backoff with deterministic ±20% jitter capped at 60 s) and connect automatically as soon as uplink connectivity is restored.  
     - **Dynamic IP tracking (DDNS):** Hostnames are re-resolved before each connection attempt, automatically adapting to changing peer IP addresses without process restarts.
9. **Structural Buffer & Queue Optimization (Memory Capping):**  
   - **Dedup hashlist cap (`FILE_STORAGE_PACKET_HASH_CAP`):** Reduced from 100,000 to 25,000 entries (saves ~3.6 MB RAM vs the old cap; the current 25,000-entry two-generation cache is ~1.2 MB estimated; retains enough history for 2-3 hours of transit traffic, fully preventing routing loops).  
   - **FFI event bridge queues (`node.rs`):** Capacities reduced from 512/256 to `DEFAULT_CONTROL_CAP = 64` and `DEFAULT_DATA_CAP = 32`. The C event loop drains events every 500 ms, keeping queues virtually empty.  
   - **Pathfinder lifespan & tags (`constants.rs`):** Route lifetime (`PATHFINDER_EXPIRY_SECS`) reduced from 7 days to 2 days, and path request tags (`MAX_PATH_REQUEST_TAGS`) from 32,000 to 8,000. Stale paths are evicted faster, while Reticulum reactive discovery re-queries active routes on demand.  
   - **Interface announce queues (`MAX_QUEUED_ANNOUNCES_PER_INTERFACE`):** Reduced from 16,384 to 512. Prevents megabytes of RAM from buffering delayed announces on throttled interfaces.
10. **Storage Lifecycle & Database Retention Optimizations (`known_destinations` & `ratchets`):**  
    - **Elimination of perpetual timestamp refresh:** Fixed an issue in `storage.rs` where periodic flush (configured `flush_interval = 900` in the sample config, 15 minutes; library default `DEFAULT_FLUSH_INTERVAL_SECS = 3600`) unconditionally updated the timestamps of all known destinations to `now` (`e.timestamp = timestamp`), preventing entries from ever expiring and ballooning the database to 17,368 entries (2.24 MB).  
    - **True event timestamps:** Timestamps now update only when an actual announce arrives (`set_identity`), mirroring the reference Python Reticulum design (`Identity.remember`).  
    - **Elimination of disk recombine on flush:** Removed legacy on-disk recombination (`kd_store.load_all()`) in `flush_off_lock`. The memory snapshot is written atomically directly to disk without reviving expired entries, matching modern Python Reticulum behavior where disk recombining is deprecated.  
    - **Automatic retention & capacity caps:** Enforced `MAX_KNOWN_DESTINATIONS = 5,000` and `DEFAULT_IDENTITY_CAP = 5,000` both in memory and during flush snapshotting. Destinations inactive for > 30 days are pruned at flush and boot.  
    - **In-memory ratchet storage & flash wear elimination:** Remote ratchet keys received from announces are maintained strictly in RAM (< 500 KB), completely eliminating write-through of thousands of individual files to flash storage, reclaiming ~37 MB of disk space, and cutting flash write cycles by 99.9%. Local destination ratchet keys remain safely persisted.
11. **Dynamic Multi-Page Serving & Zero-Downtime Hot Reloading (NomadNet):**  
    - **On-demand `mtime` cache:** Page content is no longer frozen in memory at boot. An LRU cache (16 slots) checks file modification time (`stat()`) on every request. If a `.mu` file was edited or uploaded via SCP, it is reloaded and packaged into MessagePack on the fly without restarting the daemon.  
    - **Arbitrary page naming & microblog support:** The C wrapper dynamically maps any requested subpath under `/page/` (e.g. `/page/blog-post.mu`, `/page/about.mu`) to the corresponding file in `posts/`, with strict path-traversal sanitization.  
    - **Automatic background registration:** The event loop scans `posts/` every 30 seconds, automatically registering new `.mu` files with the Reticulum core without network interruption.
12. **Unified Tokio Runtime & Single-Threaded Core Scheduling:**  
    - **Elimination of duplicated Tokio runtime:** Consolidated the FFI event bridge and driver network I/O into a single shared Tokio runtime instance (`reticulum-node`). Eliminated the redundant second runtime (`tokio-runtime-w`), dropping an idle OS worker thread, a duplicate epoll instance, and redundant timer wheels.  
    - **Gated traffic counter thread:** Gated `spawn_traffic_counter` behind `#[cfg(feature = "rpc")]`, removing the 1-second waking loop and dedicated OS thread when RPC is disabled.  
    - **Clamped thread stacks:** Bounded the `reticulum-node` worker thread stack to 128 KB via `.thread_stack_size(128 * 1024)`. In the historical 2026-09-28 telemetry snapshot, overall system threads dropped to 3, `VmSize` dropped to 19.8 - 25.0 MB, and `VmPeak` dropped from 47.8 MB to ~27.5 MB (saving over 20 MB of peak RAM).
13. **MIPS Hardware Acceleration & Zero-Overhead Packet Deduplication:**  
    - **Curve25519 unrolled loops (`opt-level = 3`):** Configured package-level release profile overrides for `curve25519-dalek`, `ed25519-dalek`, and `x25519-dalek`. LLVM unrolls 32-bit field multiplications, boosting link handshakes and packet verification by 30-40% on MIPS without FPU.  
    - **Direct 8-byte digest hasher (`FastHashBuilder`):** Replaced standard SipHash-1-3 in `packet_cache` with a transparent hasher that takes the first 8 bytes of the SHA-256 digest in a single instruction. Cuts transit packet deduplication overhead from ~250 CPU cycles to zero.  
    - **Dead-weight dependency elimination:** Removed regex engine dependencies (`regex-automata`, `regex-syntax`) and optionalized `serde_json`, shrinking the binary by over 114 KB.
14. **Security Hardening, Static Analysis & Sanitizer-Covered Tests:**  
    - **Path traversal & injection hardening:** The NomadNet handler enforces strict validation on requested subpaths: rejects traversal sequences (`..`), slashes, backslashes, hidden dotfiles (`.env`, `.git`, `.hidden.mu`), and non-`.mu` file extensions. Boundary checks on `snprintf` prevent buffer truncation exploits.  
    - **ASan/UBSan C unit tests:** `clevnode/test_security.c` is compiled with `-fsanitize=address,undefined` in CI (`.github/workflows/release.yml`) and exercises valid path lookup, path-traversal rejection (including hidden dotfiles and oversized inputs), 16-slot LRU eviction, `mtime` hot reload, and cache cleanup. It does not run full daemon teardown or live link transfers.  
    - **Shutdown cleanup path:** `clevnode.c` frees the task queue, link states, pending response queues, and LRU cache slots during teardown; CI tests exercise only the cache-cleanup portion, not a full daemon shutdown under active links.  
    - **Static analysis:** `clevnode.c` builds cleanly under `gcc -fanalyzer -Wall -Wextra -Werror` with zero warnings (also run locally on the current tree); this is static tooling evidence, not a formal proof of memory safety.

### 5.1 RNS 1.6.2 / v0.1.3 Protocol Features

- **Q8.8 proof-of-work stamps for all three RNS 1.6.2 primitives:**
  - Destination announces: trailing 18-byte `0xC1` `ext_payload` (marker + flags + 14-byte stamp + 2-byte `lr_cost`), stripped/validated after Ed25519 signature verification; stamp material is 90 bytes (`dest_hash` 16 + `public_key` 64 + `name_hash` 10).
  - 64-byte path requests: 16-byte `ext_payload` (`0xC1` + flags + 14-byte stamp); stamp material is 32 bytes (`dest_hash` 16 + `tag` 16).
  - Link-request X25519 keystamps: `Link::new_outgoing_with_stamp`, `validate_link_request_keystamp`, retry key regeneration, and a `destination_lr_costs` cache bounded to 4096 entries.
- **Defaults and `[stamps]` config:** destination cost `23.5`, destination value `25.0`, path-request cost/value `~15.8` (Q8.8 value `4045`), link-request cost `12.5`; global caps `STAMP_COST_CAP = 100` and `LINK_COST_CAP = 40`. Supported keys: `destination_cost`, `destination_value`, `pr_cost`, `pr_value`, `lr_cost`, `enforce_stamps` (alias `stamps_enforced`), `lr_stamps_enforced` (alias `enforce_lr_stamps`), `stamp_destinations`, `stamp_prs`, `stamp_lrs`, `always_stamp_lrs`. Outbound stamping is enabled by default for config-loaded nodes (`stamp_destinations`, `stamp_prs`, `stamp_lrs`, `always_stamp_lrs = true`); RX enforcement is opt-in (`enforce_stamps = false`, `lr_stamps_enforced = false`). `destination_cost` is also accepted in `[reticulum]`.
- **Persistent `.dstamp` cache:** `.reticulum/storage/stamps/<dest_hash_hex>.dstamp`, written in Python RNS 1.6.2 MessagePack format (`{v: 1, stamp: <14 bytes>, value: <float64>, generated: <unix timestamp>}`) via `<hex>.dstamp.tmp` + `sync_all` + rename. A background `lev-dstamp` worker defers announces through `pending_stamped_announces`, uses up to `min(cores, 4)` threads, and spawns no extra thread on single-core targets.
- **Offline stamp generator:** `leviculum-stampgen` is published as `leviculum-stampgen-v0.1.3-x86_64-generic-static.zip`. Usage: `leviculum-stampgen --identity <file> --app <name> [--aspects a,b] --storage <dir> [--value 25.0] [--threads 0] [--force]` (`--help` exits 2). Copy the generated `.dstamp` into the router's `.reticulum/storage/stamps/` before first boot to avoid cold-start mining on constrained CPUs.
- **`static_transport_identity`:** when `enable_transport = no` and `static_transport_identity = no`, the node uses an ephemeral in-memory transport identity, does not persist `transport_identity`, and automatically disables `discoverable` on interfaces.
- **Interface discovery:** keys `discoverable`, `discovery_name`, `reachable_on`, `latitude`, `longitude`, `height` (alias `altitude`), `discovery_announce_interval`, `discovery_lxmf_address` / `op_addr` (32 hex chars, optional `<...>`), `discovery_encrypt`, and `[reticulum] network_identity` (identity file path). `discovery_announce_interval >= 300` is stored as seconds; values `< 300` are treated as minutes with a 5-minute floor; default is 6 hours. Discovery descriptors support only `TCPServerInterface`, `BackboneInterface`, and `RNodeInterface`; other types (including `I2PInterface`) log a warning and are skipped. Discovery announce emission uses `WORKBLOCK_EXPAND_ROUNDS_FAST = 0` with a legacy 20-round HKDF fallback on receive; map keys include `0xF0` (`OP_ADDR`), `0xFA` (`PR_COST`), `0xFB` (`DST_COST`), `0xFC` (`TRANSPORT_VERS`), and `0xFD` (`TRANSPORT_IMPL`). Setting `[reticulum] transport_impl` enables `TunnelExtInfo` metadata (`0xFD` impl, `0xFC` version defaulting to crate version `0.8.1`, `0x01` transport flag, `0xFB` `dst_cost`, `0xFA` `pr_cost`, costs 0 unless `enforce_stamps` is enabled).
- **Network hygiene and event-loop tuning:** periodic local re-announcement interval is now 4 hours (`NODE_REANNOUNCE_INTERVAL = 14400`); TCP reconnects re-apply IFAC but do not re-announce local destinations; wire hop limit uses `PATHFINDER_MAX_HOPS = 128` (announces with post-increment hops `> 128` are dropped before storage/rebroadcast, forwarding drops at `>= 128`); replayed announces are dropped as `AnnounceReplay` with emission-timestamp deduplication in the announce queue; bulk housekeeping is throttled to 30 seconds (`HOUSEKEEPING_INTERVAL_MS = 30_000`); accepted dynamic TCP interfaces inherit bitrate/announce-cap pacing from the listener; discovery metadata `transport_impl`/`transport_vers` and coordinate fields are emitted on discoverable interface announces.

---

### 6. Hardware Support & Architectures

Official standalone static release archives are built for **6 hardware architectures**; pre-release verification runs `clevnode --version` under QEMU user-mode emulation for the 5 non-host architectures and natively for x86_64:

* **MIPS Big-Endian (`mips-unknown-linux-musl`):** Qualcomm Atheros AR9xxx, QCA95xx, QCA55xx (OpenWrt `ath79`).
* **MIPSEL Little-Endian (`mipsel-unknown-linux-musl`):** MediaTek / Ralink MT7620, MT7621, MT7628 (OpenWrt/Keenetic `ramips`).
* **ARMv7-A 32-bit (`armv7-unknown-linux-musleabihf`):** Cortex-A7/A9, Raspberry Pi 2 / Zero 2W, Orange Pi (hard-float).
* **ARM64 / AArch64 (`aarch64-unknown-linux-musl`):** Cortex-A53/A72, Raspberry Pi 3/4/5, modern ARM routers and VPS.
* **x86_64 (`x86_64-unknown-linux-musl`):** 64-bit Intel / AMD servers, PC, and VPS.
* **i686 (`i686-unknown-linux-musl`):** 32-bit x86 legacy hardware and thin clients.
* **Hardware FPU:** Not required on MIPS/MIPSEL; soft-float math is statically linked (`-msoft-float`).
* **Kernel Compatibility:** Compiled with `musl libc`, which requires a minimum of **Linux 2.6.39**. While 2.6.39 has not been validated on physical hardware, it is expected to function thanks to the Linux syscall ABI stability. **Fully verified on Linux kernel 3.4.103-rt119**. Modern kernels (4.x, 5.x, 6.x) are supported natively.

> **Automated Multi-Architecture Releases:**  
> Standalone static release archives with pre-release execution verification (`clevnode --version` under QEMU user-mode emulation for the 5 non-host architectures and natively for x86_64) are automatically compiled and published for all 6 target architectures in GitHub Releases. Releases also include a static x86_64 `leviculum-stampgen` archive.

---

### 7. Cryptographic Identity & Ecosystem Architecture

The node uses two critical 64-byte key files:

1. **`identities/lblogd`** (64 bytes): Permanent keypair for the NomadNet site (`nomadnetwork` / `node` destination).
2. **`.reticulum/storage/transport_identity`** (64 bytes): Master transport identity for the Reticulum router. **Must never be deleted.**

Both files are raw 64-byte combined private keys: X25519 key bytes `0..32` followed by Ed25519 key bytes `32..64`.

#### Base32 Key Structure (Masked Example):
```text
WDHJGSJFCZ3E72YE6L7LQKDKW46BHA6Q56Q*************************************************RQTWUQ=
```

#### Linked Personal Node Ecosystem:
* **Identity Hash:** `c1cfe6b1620ff4515f48********fa8c`
* **NomadNet Router URL:** `nomad://eeccf2849599909527d4********141`
* **Personal Messaging Address (LXMF):** `lxmf:bff56bcc8ec6e1b49759********16b0`

As long as the same `lblogd` key file is preserved, your NomadNet site and your LXMF messaging address remain permanent across all devices.

---

### 8. Network Configuration (`clevnode/reticulum/config`, deployed as `.reticulum/config`)

```ini
[reticulum]
# Node name broadcast across the network.
# If omitted, defaults to "Clevnode" (capitalized).
node_name = Router Node

# Enable forwarding of packets for other mesh nodes.
enable_transport = yes

# Keep the persisted transport_identity even when enable_transport = no (RNS 1.6.2+).
# static_transport_identity = yes

# Expose local shared-instance IPC (abstract Unix socket \0rns/<instance_name> on Linux).
# Python RPC utilities (rnstatus/rnpath) additionally require the optional `rpc` build feature.
share_instance = yes

# TCP loopback port for shared-instance IPC; used only on the AF_INET/Windows or
# shared_instance_type = tcp path (unused on Linux AF_UNIX).
shared_instance_port = 37428

# Interval for writing state to disk in seconds (sample config: 15 minutes; library default: 3600).
flush_interval = 900

[logging]
# RNS 0-7 loglevel parser compatibility key. clevnode does not call lev_log_set_level;
# the FFI default is LEV_LOG_OFF (0). FFI levels 0..5: OFF/ERROR/WARN/INFO/DEBUG/TRACE.
loglevel = 1

# RNS 1.6.2 / RMAP v5.0 PoW stamps (optional; commented defaults shown).
# Outbound stamping is enabled by default for config-loaded nodes; RX enforcement is opt-in.
# [stamps]
# destination_cost = 23.5
# destination_value = 25.0
# pr_cost = 15.8
# pr_value = 15.8
# lr_cost = 12.5
# enforce_stamps = no
# lr_stamps_enforced = no
# stamp_destinations = yes
# stamp_prs = yes
# stamp_lrs = yes
# always_stamp_lrs = yes

[interfaces]
  # Local Wi-Fi / Ethernet server interface for client connections.
  # Discovery supports only TCPServerInterface, BackboneInterface, and RNodeInterface.
  [[Local Wi-Fi Server]]
    type = TCPServerInterface
    enabled = yes
    listen_ip = 0.0.0.0
    listen_port = 4242
    # discoverable = yes
    # reachable_on = example.com
    # discovery_lxmf_address = <32-hex-operator-lxmf-address>
    # latitude = 47.37690
    # longitude = 8.54170
    # height = 408
    # discovery_announce_interval = 21600

  # Outgoing TCP link to community clearinghouse hub.
  # Unknown INI keys are tolerated and ignored by the parser.
  [[WDGWars Node]]
    type = TCPClientInterface
    enabled = yes
    target_host = rns.wdgwars.pl
    target_port = 4242

  # I2P bridge interface (OPTIONAL - comment out if not using I2P).
  # SAM bridge defaults to 127.0.0.1:7656; override with I2P_SAM_ADDRESS.
  # Accepts inbound connections when connectable = yes and dials every entry in peers.
  [[I2P Bridge Interface]]
    type = I2PInterface
    enabled = yes
    connectable = yes
    reconnect_interval = 120
    peers = wnbroeyo5kotdkq4qpitosoch4f64fiwv4uyrk7tp57w2ubthatq.b32.i2p,
            fc22dfljkpt2beq3itqjkz2k7oizuythif7aa3m73okq7mqrg66q.b32.i2p
```

---

### 9. I2P Integration Mechanics

#### Key Handling and `i2p_iface_<index>.i2p`:
Reticulum communicates with I2P via a local SAM v3 bridge (default `127.0.0.1:7656`, overridable with `I2P_SAM_ADDRESS`). For a `connectable = yes` interface, startup performs `HELLO VERSION` and `SESSION CREATE STYLE=STREAM ID=<nick> DESTINATION=TRANSIENT`. SAM returns the generated destination private key in the reply, and the node writes it to `.reticulum/storage/i2p/i2p_iface_<index>.i2p` (the index is the interface enumeration index after interface sections are sorted by name; typically `0` for a single I2P section). Subsequent starts reuse the stored key and derive the same persistent `.b32.i2p` address. `peers` entries spawn outbound client sub-interfaces. No `DEST GENERATE` SAM command is invoked at runtime; `I2PInterface` is not discoverable (discovery supports only `TCPServerInterface`, `BackboneInterface`, and `RNodeInterface`).

#### Clearnet <-> I2P Bridging:
With `enable_transport = yes`, the router forwards transit packets between its configured TCP and I2P interfaces. To disable transit forwarding for network isolation, set `enable_transport = no` (endpoint-only mode). `mode = boundary` is not a hard isolation barrier: in transport it withholds transit announces only when the learned path came from a `Roaming` interface, while `Boundary` still relays transit announces learned from other interface modes. Current I2P sub-interfaces are spawned as self-managed interfaces in `Full` mode regardless of a `mode` key.

#### Public Bootstrap Peers:
The `peers` listed in the config are public community beacons. Sharing them is safe and encouraged; however, do not share private `.b32.i2p` addresses if your service is meant to stay unlisted.

---

### 10. Network Warm-Up & Convergence

Reticulum builds path tables reactively via cryptographically signed announces. On a fresh startup, route discovery takes **5–15 minutes**. Allow the node to warm up before expecting immediate responses from distant destinations.

---

### 11. Build Instructions

#### MIPS Big-Endian Routers (`build_mips_be.sh`)

```bash
# Install prerequisites on Ubuntu/Debian x86_64 host
sudo apt update && sudo apt install -y git curl wget gcc make tar xz-utils
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly

# Standard incremental build (~2-3 seconds)
./build_mips_be.sh

# Build with extreme binary stripping
./build_mips_be.sh --sstrip

# Complete clean build
./build_mips_be.sh --clean
```

#### x86_64 Linux Servers / VPS (`build_x86_64.sh`)

Fully automated static build for 64-bit Linux servers and VPS (`x86_64-unknown-linux-musl`):

```bash
# Automated x86_64 build
./build_x86_64.sh

# Clean and rebuild
./build_x86_64.sh --clean
```

> [!IMPORTANT]
> **Size Optimization Note:** When building the Rust library manually via `cargo`, pass `RUSTFLAGS="-C force-unwind-tables=no -C embed-bitcode=no"` for `leviculum-ffi` builds (`build_x86_64.sh`, `build_mips_be.sh`, and the main release CI build all do this). Without `-C force-unwind-tables=no`, `rustc` generates DWARF `.eh_frame` unwind tables for every function, which GNU `strip` cannot remove, inflating the static binary (prior x86_64 measurement: over 440 KB overhead). The separate CI build of `leviculum-stampgen` intentionally drops `-C embed-bitcode=no` and uses `-C force-unwind-tables=no` only (see `.github/workflows/release.yml`).

---

### 12. Router Deployment

```bash
# Transfer binary and config (masked example)
scp -P 63*** clevnode/clevnode admin@192.168.5.***:/tmp/mnt/sda1/home/lblogd/
scp -P 63*** clevnode/reticulum/config admin@192.168.5.***:/tmp/mnt/sda1/home/lblogd/.reticulum/config
```

Sample init script `/opt/etc/init.d/S90clevnode`:
```sh
#!/bin/sh
ENABLED=yes
PROG="clevnode"
DIR="/tmp/mnt/sda1/home/lblogd"
BIN="$DIR/$PROG"
LOG="$DIR/clevnode.log"

start() {
    [ "$ENABLED" != "yes" ] && return 0
    pidof "$PROG" >/dev/null && return 0
    echo -n "Starting $PROG... "
    cd "$DIR" || exit 1
    "$BIN" > "$LOG" 2>&1 &
    sleep 1
    pidof "$PROG" >/dev/null && echo "OK" || echo "FAILED"
}

stop() {
    echo -n "Stopping $PROG... "
    killall "$PROG" 2>/dev/null
    for i in 1 2; do
        sleep 1
        ! pidof "$PROG" >/dev/null && echo "OK" && return 0
    done
    killall -9 "$PROG" 2>/dev/null
    echo "Force killed"
}

case "$1" in
    start)   start ;;
    stop)    stop ;;
    restart) stop; sleep 1; start ;;
    status)  pidof "$PROG" >/dev/null && echo "Running" || echo "Stopped" ;;
    *)       echo "Usage: $0 {start|stop|restart|status}"; exit 1 ;;
esac
```

---

### 13. Storage Maintenance (`.reticulum/storage`)

* **`transport_identity`:** Router private key. **Do not delete.**
* **`packet_hashlist`:** Two-generation packet deduplication cache capped at 25,000 entries (estimated ~1.2 MB RAM). Self-managing.
* **`stamps/`:** Destination stamp cache (`<dest_hash_hex>.dstamp`, Python RNS 1.6.2 MessagePack format). Safe to delete; regenerated in the background on next announce. Can be pre-seeded with `leviculum-stampgen`.
* **`discovery/interfaces/`:** Discovered interface records; safe to delete.
* **`ratchetkeys/`:** Local destination ratchet private keys (persisted write-through). Remote known ratchets are kept in RAM.
* **`known_destinations`:** Route and identity directory. Can be safely deleted if disk space is low:
  ```sh
  /opt/etc/init.d/S90clevnode stop
  rm -f /tmp/mnt/sda1/home/lblogd/.reticulum/storage/known_destinations
  /opt/etc/init.d/S90clevnode start
  ```

---

### 14. Disclaimer

All paths, names, and network addresses are illustrative. Systems vary depending on vendor firmware and storage setups. Code and configurations are provided as-is without warranty.

---

### 15. Useful Resources

* [Live Reticulum Topology Map (Ivan Svarkovsky)](https://reticulum-topology-map.ivansvarkovsky.workers.dev/)
* [Official Reticulum Interfaces Manual](https://reticulum.network/manual/interfaces.html) [1.1.2]
* [Reticulum Implementations Comparison](https://reticulum.miraheze.org/wiki/Implementations)
* [Awesome Reticulum Directory](https://reticulum.miraheze.org/wiki/Awesome_Reticulum)
* [Reticulum Network on Dead.md](https://dead.md/docs/ham/reticulum-network) [1.4.3]
* [Reticulum via MeshChat & Yggdrasil Guide](https://devzone.org.ua/post/reticulum-vstanovlennia-na-prykladi-meshchat-z-pidkliuchenniam-cherez-yggdrasil) [1.1.2]
* [I2P Router Setup with Yggdrasil Guide](https://devzone.org.ua/post/vstanovlennia-routera-i2p-z-pidkliuchenniam-cherez-yggdrasil) [1.2.1]
* [Official Reticulum GitHub Repository](https://github.com/markqvist/reticulum)
* [Leviculum Rust Core on Codeberg](https://codeberg.org/Lew_Palm/Leviculum)
* [LXMF Protocol Specification](https://github.com/markqvist/LXMF)
* [Sideband LXMF Client](https://github.com/markqvist/sideband)
* [Reticulum Articles on DevZone](https://devzone.org.ua/topic/tag/reticulum)

---

<a id="ukrainian"></a>

### Високопродуктивний автономний вузол Reticulum та сервер NomadNet для вбудованих пристроїв, роутерів та серверів

`clevnode` - це оптимізований автономний гібридний моноліт (чистий C + статична бібліотека Rust), розроблений для цілодобової роботи як шлюз і транзитний маршрутизатор мережі Reticulum, а також легковаговий сервер сторінок NomadNet (Micron) на вбудованих роутерах, одноплатних комп'ютерах (SBC) та серверах з обмеженими ресурсами (MIPS, MIPSEL, ARMv7, ARM64, x86_64, i686).

**Етимологія:** **C-Lev-Node** = **C** (швидка C-оболонка) + **Lev**iculum (мережеве ядро) + **Node** (автономний вузол). Гра слів: **Clever Node** («Розумний вузол»).

#### Підтримувані можливості в поточній кодовій базі:
- **Повноцінний стек Reticulum:** маршрутизація пакетів, встановлення з'єднань (Links), анонси та побудова шляхів.
- **RNS 1.6.2 (RMAP v5.0) Stamps & Discovery:** Q8.8 proof-of-work стемпи для анонсів призначень, 64-байтних запитів шляху та keystamp запитів Link, постійний кеш `.dstamp` і виявлення інтерфейсів.
- **Асинхронне Rust-ядро (`leviculum`):** статично скомпільоване з `musl libc`, із глибокими низькорівневими оптимізаціями для 32-бітних архітектур без FPU (`-msoft-float`) та повною підтримкою сучасних платформ ARM та x86.
- **C-моноліт (`clevnode.c`):** асинхронний воркер, черга задач для обробки записів та 16-слотовий LRU-кеш сторінок із перевіркою `mtime` (`index.mu` прогрівається при старті).
- **Носії трафіку (Транспорт):** робота як транзитного вузла та шлюзу (включно з опційним I2P-транспортом через локальний SAM v3 Bridge, за замовчуванням `127.0.0.1:7656`, перевизначення через `I2P_SAM_ADDRESS`).
- **NomadNet / Micron:** обслуговування легковагових сторінок (запити `/page/index.mu`) з автоматичною передачею великих сторінок у вигляді складених ресурсів (Resources) при перевищенні MTU.

---

### 1. Походження, авторство та ліцензія

Проєкт поширюється на умовах ліцензії **AGPL-3.0-or-later** (GNU Affero General Public License v3 або будь-якої пізнішої версії).

* **Базовий батьківський проєкт:** [Leviculum](https://codeberg.org/Lew_Palm/leviculum)
* **Автор оригінального ядра:** Lew Palm
* **Вихідний коміт батьківського репозиторію:** `808908b12b802e76e08b4a9067137061087a0d05`
* **Автор архітектурної адаптації та C-моноліту:** Іван Сварковський ([ivansvarkovsky@gmail.com](mailto:ivansvarkovsky@gmail.com))

> **Зауваження щодо сумісності вихідного коду:**  
> До оригінальної кодової бази `leviculum` було внесено суттєві архітектурні зміни та оптимізації для роботи на 32-бітних процесорах MIPS без апаратного FPU. Через це **вихідний код ядра більше не є сумісним із поточною гілкою master батьківського репозиторію Leviculum**. Модифіковане ядро Rust постачається безпосередньо у складі цього репозиторію (каталог `leviculum/`) разом із C-оболонкою `clevnode.c` та складальними скриптами.
>
> **Актуальність вихідного коду:**  
> Найновіші та найактуальніші виправлення, оптимізації пам'яті та патчі стабільності підтримуються безпосередньо у вихідному коді репозиторію (гілка `main`). Готові скомпільовані бінарні файли в релізах GitHub фіксують окремі контрольні етапи та можуть відставати від поточного стану коду. Для отримання максимальної швидкодії та найсвіжіших виправлень рекомендується пряма компіляція з вихідних текстів за допомогою `./build_mips_be.sh`.

---

### 2. Реальні показники споживання ресурсів і тривала телеметрія

Примітка (історичний зріз): Усі показники пам'яті, процесора та системних ресурсів у таблицях нижче виміряні 2026-09-28 (збірка епохи v0.1.2) на реальному MIPS-обладнанні - фізичному роутері **ASUS RT-AC57U V3** (Qualcomm Atheros QCA9563, 32-бітний MIPS 74Kc 775 МГц, 128 МБ RAM, OpenWrt ath79, ядро Linux 3.4.103-rt119) під навантаженням 24/7 (20-30 пірів Reticulum, клірнет та I2P, 5 000 ідентичностей і 18 000+ дедуплікаційних хешів). На v0.1.3 ці показники не перемірялися. Рядок розміру виконуваного файлу відображає фактичні релізні артефакти v0.1.3.

#### Телеметрія тривалої стабільності (історичний зріз, 2026-09-28):
* **Час безперервної роботи процесу:** 198 000 секунд (понад 55,0 годин безперервного виконання).
* **Аптайм самого роутера:** 200 000 секунд (~55,6 годин).
* **Середнє навантаження на процесор (CPU):** **~22.83%** під час обробки транзитного трафіку, сесій I2P SAM та видачі ресурсів NomadNet.
* **Надійність:** Повна відсутність витоків пам'яті, збоїв OOM (Out of Memory), апаратних винятків `SIGBUS` чи панік рантайму Rust.

| Метрика | Виміряне значення | Опис |
|:---|:---|:---|
| **Точний розмір бінарного файлу (v0.1.3)** | **1.32&nbsp;&#8209;&nbsp;2.44&nbsp;MiB** | Статичні бінарники `musl libc` за архітектурами (діапазон для всіх 6 цілей; точні розміри нижче) |
| **VmRSS (холодний старт)** | **3.7&nbsp;МБ** | Зафіксовано одразу після ініціалізації стека |
| **VmRSS (під безперервним навантаженням 24/7)** | **18.5&nbsp;&#8209;&nbsp;22.0&nbsp;МБ** | Стабілізована резидентна пам'ять під навантаженням 20-30 пірів і 5 000 вузлів |
| **VmSize / VSZ (віртуальна пам'ять)** | **19.8&nbsp;&#8209;&nbsp;25.0&nbsp;МБ** | Загальний простір віртуальних адрес (скорочено з 33.2 МБ) |
| **VmPeak (піковий сплеск споживання)** | **27.5&nbsp;&#8209;&nbsp;30.0&nbsp;МБ** | Максимальне значення під час періодичного скидання бази (скорочено з 47.8 МБ) |
| **VmSwap (використання swap)** | **0&nbsp;&#8209;&nbsp;3.5&nbsp;МБ** | Мінімальне звернення до накопичувача під транзитним навантаженням |

Точні розміри виконуваних файлів v0.1.3: `aarch64` 1 385 528 Б (1.32 MiB); `armv7` 1 582 700 Б (1.51 MiB); `i686` 1 776 304 Б (1.69 MiB); `x86_64` 1 874 384 Б (1.79 MiB); `mipsel` 2 554 252 Б (2.44 MiB); `mips` 2 556 856 Б (2.44 MiB).

#### Розподіл потоків у системі:
У системі постійно працюють **3 постійних активних потоки** (плюс тимчасові сервісні завдання резолвінгу DNS):
1. **Головний потік (C):** Ініціалізація, конфігурація та неблокуючий цикл обробки мережевих подій (`Event Loop`).
2. **Потік воркера (C, `pthread`):** Асинхронна відправка відповідей та керування чергою ресурсів на кожен Link через чергу задач (пошук сторінок і пакування MessagePack виконуються в головному потоці; стек обмежено до 128 КБ).
3. **Єдиний робочий потік Tokio (Rust, `reticulum-node`):** Кооперативний планувальник для сокетів вводу-виводу, таймерів анонсів, опційних I2P SAM-тунелів та FFI-моста (стек обмежено до 128 КБ).

#### Інтерактивна карта глобальної топології мережі:
Географічна візуалізація вузлів та з'єднань мережі в реальному часі, зафіксованих цим роутером, доступна за посиланням:
* **Онлайн-карта топології:** [https://reticulum-topology-map.ivansvarkovsky.workers.dev/](https://reticulum-topology-map.ivansvarkovsky.workers.dev/)

> **Примітка щодо реалізації та меж проєкту:**  
> Веб-карта слугує демонстрацією живої телеметрії та масштабу мережі, що проходить крізь роутер. Зовнішній скрипт експорту та інфраструктура Cloudflare Worker є індивідуальними авторськими утилітами моніторингу і **не входять до складу та не поширюються в межах кодової бази цього репозиторію**.

---

### 3. Мінімальний комплект та вимоги до місця

Для автономної роботи вузла на роутері потрібні лише **3 елементи**:

1. **Виконуваний файл `clevnode`:** Скомпільований моноліт.
2. **Папка `.reticulum`:** Розташована поруч із бінарником, містить файл `config`.
3. **Скрипт запуску:** (наприклад, `/opt/etc/init.d/S90clevnode` для Entware) для автозапуску демона під час старту системи.

> **Вимоги до пам'яті накопичувача:**  
> Під час тривалої роботи (місяці безперервної маршрутизації, збереження хешів дедуплікації та шляхів) для робочих файлів вузла необхідно **щонайменше 15 МБ вільного місця** на USB-флешці або диску роутера.

> **Важливий нюанс із назвою каталогу:**  
> Під час збірки скрипт `build_mips_be.sh` створює конфігурацію в папці `clevnode/reticulum/config`. Під час перенесення на роутер (наприклад, у каталог `/tmp/mnt/sda1/home/lblogd/`) ця папка обов'язково має бути перейменована на **`.reticulum`** (із крапкою на початку).

---

### 4. Архітектура

```text
┌────────────────────────────────────────────────────────┐
│               C-оболонка (clevnode.c)                  │
│  - Керування процесом та системний виклик setsid()     │
│  - Черга завдань на м'ютексах (pthread worker)         │
│  - 16-слотовий LRU-кеш сторінок (mtime, MsgPack)       │
│  - Зв'язування запитів: Request -> Resource            │
└───────────────────────────┬────────────────────────────┘
                            │ FFI-межа (leviculum.h)
┌───────────────────────────▼────────────────────────────┐
│              Rust-ядро (libleviculum.a)                │
│  - Мережевий стек Reticulum (Packet, Link, Route)      │
│  - Асинхронний рантайм Tokio (-Zbuild-std)             │
│  - Криптографія: Curve25519, Ed25519, AES-128          │
│  - Статична лінковка з musl libc (+soft-float)         │
└────────────────────────────────────────────────────────┘
```

---

### 5. Ключові оптимізації

1. **Видалення Bluetooth (BLE) та D-Bus:**  
   Бібліотеки `bluer` та `dbus` вимкнено в `Cargo.toml`. Модуль `ble` ізольовано через `#[cfg(any())]`. Заощаджено ~6.6 МБ ОЗП та вимкнено 3 зайві фонові потоки.
2. **Вилучення Serial, RNode та KISS:**  
   Залежність `tokio-serial` прибрано. Легковаговий модуль-заглушка `tokio_serial.rs` забезпечує сумісність типів у драйвері.
3. **Обмеження буферів логів в ОЗП:**  
   У `event_log.rs` встановлено жорсткий ліміт у **1000 рядків** на дескриптор. Старі рядки видаляються через `buf.remove(0)`, що запобігає переповненню пам'яті.
4. **Модульна система Cargo Feature Flags:**  
   Бібліотеки `clap`, `serde-pickle` та `toml` зроблені опціональними. Створено прапорці `cli`, `rpc` та `toml-config`. Робота з форматом INI збережена повністю.
5. **Безпечна заглушка RPC (`remote_mgmt_dummy.rs`):**  
   Модуль `remote_mgmt.rs` вимкнено прапорцем `#[cfg(feature = "rpc")]`. Заглушка `remote_mgmt_dummy.rs` повертає `None` для запитів віддаленого керування, усуваючи паніки.
6. **Оптимізація лічильників (`CounterAtomic`, Zero-Overhead):**  
   Усунуто атомарні блокування шини на 32-бітній архітектурі MIPS.  
   *Нюанс:* Вирізано **лише деталізацію по фізичних інтерфейсах** (`lev_interface_stats_t`). Загальна статистика вузла (`lev_transport_stats`) та каналів (`lev_link_stats`) працює всередині ядра, але в C-коді навмисно не виводиться для швидкодії.
7. **Демонізація та перехоплення сигналів:**  
   Вбудовано виклик `setsid()`, що повністю від'єднує процес від TTY-терміналу. Обробник `sigaction` (`SA_SIGINFO`) зареєстровано для `SIGTERM`; він фіксує сигнал, **PID та UID процесу-ініціатора** і запитує завершення. Сигнали `SIGINT` та `SIGPIPE` ігноруються (`SIG_IGN`), щоб уникнути випадкового переривання з TTY та помилок запису при обриві з'єднання.
8. **Асинхронне розпізнавання DNS та безперервний запуск:**  
   - *Проблема:* Синхронний резолвінг DNS (`to_socket_addrs()`) на етапі ініціалізації інтерфейсів призводив до аварійного завершення роботи демона з помилкою `configuration error (-6)`, якщо віддалений пір (наприклад, `rns.wdgwars.pl` або DDNS) був недоступний при старті або WAN-інтерфейс ще не піднявся.  
   - *Рішення:* Резолвінг доменних імен перенесено з етапу ініціалізації всередину фонового асинхронного циклу повторного підключення (`tcp_client_reconnect_loop` через `tokio::net::lookup_host`).  
   - *Переваги:*  
     - **Безперервний запуск:** Нода гарантовано стартує завжди, успішно піднімаючи всі доступні локальні інтерфейси (Wi-Fi, I2P, локальні TCP) навіть без інтернету на роутері.  
     - **Динамічне перепідключення:** Проблемні інтерфейси повторюють спроби з `reconnect_interval` (за замовчуванням 5 с для перших 3 спроб, далі експоненційна затримка з детермінованим джитером ±20%, обмежена 60 с) і автоматично підключаються, щойно мережа відновлюється.
     - **Відстеження зміни IP (DDNS):** DNS резолвиться перед кожною спробою з'єднання, автоматично реагуючи на зміну динамічної IP-адреси віддаленого піра.
9. **Оптимізація структурних буферів та черг в ОЗП:**  
   - **Кеш дедуплікації пакетів (`FILE_STORAGE_PACKET_HASH_CAP`):** Зменшено зі 100 000 до 25 000 записів (економія ~3.6 МБ ОЗП відносно старого ліміту; поточний двопоколінний кеш на 25 000 записів орієнтовно ~1.2 МБ; зберігає історію за 2-3 години транзиту для повного захисту від петель).
   - **Черги моста подій FFI (`node.rs`):** Місткість черг C-Rust моста зменшено з 512/256 до `DEFAULT_CONTROL_CAP = 64` та `DEFAULT_DATA_CAP = 32`. C-цикл обробляє події кожні 500 мс, тому черги залишаються практично порожніми.  
   - **Час життя шляхів і тегів (`constants.rs`):** Термін придатності маршруту (`PATHFINDER_EXPIRY_SECS`) скорочено з 7 діб до 2 діб, а ліміт тегів (`MAX_PATH_REQUEST_TAGS`) - з 32 000 до 8 000.  
   - **Черги анонсів інтерфейсів (`MAX_QUEUED_ANNOUNCES_PER_INTERFACE`):** Зменшено з 16 384 до 512, що усуває буферизацію тисяч анонсів на шейпованих каналах.
10. **Оптимізація життєвого циклу сховища та ліміти бази (`known_destinations` та `ratchets`):**  
    - **Виправлення бага нескінченного оновлення:** У `storage.rs` ліквідовано цикл у `take_flush_snapshot`, який під час періодичного скидання (у прикладі конфігу `flush_interval = 900` = 15 хвилин; бібліотечний дефолт `DEFAULT_FLUSH_INTERVAL_SECS = 3600`) перезаписував таймстампи абсолютно всіх записів на поточний час (`e.timestamp = now`), через що база розросталася без обмежень (досягаючи 17 368 записів і 2.24 МБ).
    - **Справжні таймстампи подій:** Таймстамп фіксується лише при фактичному надходженні анонсу (`set_identity`), строго відповідно до еталону Python Reticulum (`Identity.remember`).  
    - **Ліквідація злиття з диском при скиданні:** Видалено рудимент перечитування диска (`kd_store.load_all()`) у `flush_off_lock`. Снапшот пам'яті записується на диск напряму й атомарно без повторного воскресіння видалених записів, що відповідає актуальній архітектурі Python Reticulum.  
    - **Автоматична очистка та ліміти:** Запроваджено ліміт `MAX_KNOWN_DESTINATIONS = 5 000` та `DEFAULT_IDENTITY_CAP = 5 000` в пам'яті та безпосередньо при створенні снапшота для диска. Записи, старіші за 30 днів, автоматично відсікаються при збереженні та старті.  
    - **Зберігання ратчетів в ОЗП та захист флеш-пам'яті:** Публічні ратчети з анонсів зберігаються виключно в оперативній пам'яті (< 500 КБ ОЗП). Повністю виключено запис тисяч дрібних файлів на накопичувач, вивільнено ~37 МБ дискового простору та зменшено цикли запису на 99.9%. Власні ключі призначень надійно зберігаються на диску.
11. **Динамічне обслуговування багатьох сторінок та гаряче оновлення без перезапуску (NomadNet):**  
    - **Ледачий кеш за часом модифікації (`mtime`):** Вміст сторінок більше не фіксується в ОЗП намертво при старті. LRU-кеш (16 слотів) перевіряє системний `stat()` при кожному реальному зверненні. Якщо файл на диску було змінено, він автоматично перечитується на льоту без перезапуску демона.  
    - **Підтримка мікроблогу та довільних імен сторінок:** C-оболонка динамічно зіставляє будь-які запити в межах `/page/` (наприклад, `/page/blog-post.mu`, `/page/about.mu`) з файлами в папці `posts/` із захистом від path-traversal.  
    - **Фонова автореєстрація нових сторінок:** Цикл подій кожні 30 секунд сканує каталог `posts/` і автоматично реєструє нові `.mu` файли в ядрі Reticulum без розриву транзитних з'єднань.
12. **Об'єднання рантаймів Tokio та ліквідація зайвих потоків ОС:**  
    - **Ліквідація дублюючого екземпляра Tokio:** FFI-міст подій та мережевий ввід/вивід драйвера об'єднані в єдиний рантайм Tokio (`reticulum-node`). Усунуто окремий потік воркера (`tokio-runtime-w`), дублюючий epoll та зайві таймерні колеса.  
    - **Відключення фонового лічильника швидкості:** Запуск потоку `spawn_traffic_counter` ізольовано під `#[cfg(feature = "rpc")]`, усуваючи щосекундні перемикання контексту процесора.  
    - **Фіксація стека воркера:** Стек воркера `reticulum-node` обмежено до 128 КБ (`thread_stack_size(128 * 1024)`). Кількість постійних потоків процесу скорочено до 3; в історичному зрізі телеметрії від 2026-09-28 віртуальне адресне середовище (`VmSize`) впало до 19.8 - 25.0 МБ, а піковий сплеск пам'яті (`VmPeak`) скоротився з 47.8 МБ до ~27.5 МБ (економія понад 20 МБ пікового ОЗП).
13. **Апаратна оптимізація MIPS та миттєва дедуплікація пакетів:**  
    - **Розгортання циклів Curve25519 (`opt-level = 3`):** Для пакетів `curve25519-dalek`, `ed25519-dalek` та `x25519-dalek` увімкнено максимальну оптимізацію в профілі `release`. Компілятор розгортає 32-бітну арифметику полів, прискорюючи рукостискання Link та перевірку підписів на 30-40% на MIPS без FPU.  
    - **Прямий 8-байтний хешер (`FastHashBuilder`):** Стандартний SipHash-1-3 у `packet_cache` замінено на прозорий хешер, що зчитує перші 8 байт SHA-256 за 1 інструкцію. Накладні витрати CPU на дедуплікацію транзитних пакетів зведено до нуля.  
    - **Вирізання мертвого коду:** Повністю видалено бібліотеки регулярних виразів (`regex-automata`, `regex-syntax`) та зроблено опціональним `serde_json`, заощадивши понад 114 КБ розміру бінарника.
14. **Посилення безпеки, статичний аналіз та тести під санітизаторами:**  
    - **Захист від Path Traversal та ін'єкцій:** Обробник NomadNet здійснює сувору валідацію вхідних шляхів: відхиляє послідовності обходу каталогів (`..`), прямі та зворотні слеші, приховані системні файли (`.env`, `.git`, `.hidden.mu`) та розширення, відмінні від `.mu`. Перевірка меж `snprintf` виключає атаки на основі усічення шляхів.  
    - **Тести ASan/UBSan:** `clevnode/test_security.c` компілюється з `-fsanitize=address,undefined` у CI (`.github/workflows/release.yml`) і перевіряє валідні шляхи, відхилення path-traversal (зокрема приховані dotfiles та наддовгі вхідні рядки), витіснення 16-слотового LRU, гаряче перезавантаження за `mtime` та очищення кешу. Повне завершення демона та живі передачі Link у тестах не покриваються.  
    - **Шлях завершення процесу:** `clevnode.c` звільняє чергу задач, стани Link, черги відповідей та слоти LRU-кешу під час завершення; CI-тести перевіряють лише частину з очищенням кешу, а не повне завершення демона з активними Link.  
    - **Статичний аналіз:** `clevnode.c` проходить `gcc -fanalyzer -Wall -Wextra -Werror` без попереджень (також перевірено локально); це інструментальна статична перевірка, а не формальне підтвердження безпеки пам'яті.

### 5.1 Протокольні можливості RNS 1.6.2 / v0.1.3

- **Q8.8 proof-of-work стемпи для всіх трьох примітивів RNS 1.6.2:**
  - Анонси призначень: кінцевий 18-байтний `0xC1` `ext_payload` (маркер + прапорці + 14-байтний стемп + 2-байтний `lr_cost`), який знімається/перевіряється після перевірки підпису Ed25519; матеріал стемпа - 90 байт (`dest_hash` 16 + `public_key` 64 + `name_hash` 10).
  - 64-байтні запити шляху: 16-байтний `ext_payload` (`0xC1` + прапорці + 14-байтний стемп); матеріал стемпа - 32 байти (`dest_hash` 16 + `tag` 16).
  - X25519 keystamp запитів Link: `Link::new_outgoing_with_stamp`, `validate_link_request_keystamp`, повторна генерація ключа при спробі та кеш `destination_lr_costs` до 4096 записів.
- **Дефолти та `[stamps]`:** вартість призначення `23.5`, значення `25.0`, вартість/значення запиту шляху `~15.8` (Q8.8 `4045`), вартість Link-запиту `12.5`; глобальні обмеження `STAMP_COST_CAP = 100` і `LINK_COST_CAP = 40`. Підтримувані ключі: `destination_cost`, `destination_value`, `pr_cost`, `pr_value`, `lr_cost`, `enforce_stamps` (аліас `stamps_enforced`), `lr_stamps_enforced` (аліас `enforce_lr_stamps`), `stamp_destinations`, `stamp_prs`, `stamp_lrs`, `always_stamp_lrs`. Вихідне стемпування ввімкнено за замовчуванням для вузлів із завантаженим конфігом (`stamp_destinations`, `stamp_prs`, `stamp_lrs`, `always_stamp_lrs = true`); перевірка на RX - опційна (`enforce_stamps = false`, `lr_stamps_enforced = false`). `destination_cost` також приймається у `[reticulum]`.
- **Постійний кеш `.dstamp`:** `.reticulum/storage/stamps/<dest_hash_hex>.dstamp`, запис у форматі MessagePack Python RNS 1.6.2 (`{v: 1, stamp: <14 байт>, value: <float64>, generated: <unix timestamp>}`) через `<hex>.dstamp.tmp` + `sync_all` + rename. Фоновий воркер `lev-dstamp` відкладає анонси через `pending_stamped_announces`, використовує до `min(cores, 4)` потоків і не створює додаткового потоку на одноядерних цілях.
- **Офлайн-генератор стемпів:** `leviculum-stampgen` публікується як `leviculum-stampgen-v0.1.3-x86_64-generic-static.zip`. Використання: `leviculum-stampgen --identity <file> --app <name> [--aspects a,b] --storage <dir> [--value 25.0] [--threads 0] [--force]` (`--help` завершується з кодом 2). Скопіюйте `.dstamp` у `.reticulum/storage/stamps/` роутера до першого запуску, щоб уникнути майнінгу на холодному старті на слабких CPU.
- **`static_transport_identity`:** коли `enable_transport = no` і `static_transport_identity = no`, вузол використовує ефемерну identity у пам'яті, не зберігає `transport_identity` і автоматично вимикає `discoverable` на інтерфейсах.
- **Виявлення інтерфейсів:** ключі `discoverable`, `discovery_name`, `reachable_on`, `latitude`, `longitude`, `height` (аліас `altitude`), `discovery_announce_interval`, `discovery_lxmf_address` / `op_addr` (32 hex-символи, опційно `<...>`), `discovery_encrypt` і `[reticulum] network_identity` (шлях до файлу identity). `discovery_announce_interval >= 300` зберігається як секунди; значення `< 300` трактуються як хвилини з мінімумом 5 хвилин; дефолт - 6 годин. Дескриптори discovery підтримують лише `TCPServerInterface`, `BackboneInterface` та `RNodeInterface`; інші типи (включно з `I2PInterface`) логують попередження і пропускаються. Емісія discovery-анонсів використовує `WORKBLOCK_EXPAND_ROUNDS_FAST = 0` з legacy-фолбеком на 20 раундів HKDF при прийомі; ключі мапи включають `0xF0` (`OP_ADDR`), `0xFA` (`PR_COST`), `0xFB` (`DST_COST`), `0xFC` (`TRANSPORT_VERS`) і `0xFD` (`TRANSPORT_IMPL`). Встановлення `[reticulum] transport_impl` вмикає метадані `TunnelExtInfo` (`0xFD` impl, `0xFC` версія за замовчуванням - версія крейта `0.8.1`, `0x01` прапорець транспорту, `0xFB` `dst_cost`, `0xFA` `pr_cost`; витрати 0, якщо `enforce_stamps` вимкнено).
- **Мережева гігієна та тюнінг циклу подій:** періодичний локальний реанонс тепер кожні 4 години (`NODE_REANNOUNCE_INTERVAL = 14400`); перепідключення TCP відновлює IFAC, але не реанонсить локальні призначення; обмеження хопів `PATHFINDER_MAX_HOPS = 128` (анонси з post-increment hops `> 128` відкидаються до збереження/реброадкасту, пересилання відкидається при `>= 128`); повторні анонси відкидаються як `AnnounceReplay` з дедуплікацією за таймстампом емісії в черзі анонсів; масове прибирання обмежено 30 секундами (`HOUSEKEEPING_INTERVAL_MS = 30_000`); прийняті динамічні TCP-інтерфейси успадковують bitrate/announce-cap pacing від слухача; метадані discovery `transport_impl`/`transport_vers` та координати надсилаються в анонсах discoverable-інтерфейсів.

---

### 6. Апаратна платформа та підтримувані архітектури

Офіційні автономні статичні релізні архіви збираються для **6 апаратних архітектур**; передрелізна перевірка запускає `clevnode --version` через емуляцію QEMU user-mode для 5 не-хостових архітектур і нативно для x86_64:

* **MIPS Big-Endian (`mips-unknown-linux-musl`):** Qualcomm Atheros AR9xxx, QCA95xx, QCA55xx (таргет OpenWrt `ath79`).
* **MIPSEL Little-Endian (`mipsel-unknown-linux-musl`):** MediaTek / Ralink MT7620, MT7621, MT7628 (OpenWrt/Keenetic `ramips`).
* **ARMv7-A 32-bit (`armv7-unknown-linux-musleabihf`):** Cortex-A7/A9, Raspberry Pi 2 / Zero 2W, Orange Pi (hard-float).
* **ARM64 / AArch64 (`aarch64-unknown-linux-musl`):** Cortex-A53/A72, Raspberry Pi 3/4/5, сучасні ARM-роутери та VPS.
* **x86_64 (`x86_64-unknown-linux-musl`):** 64-бітні сервери Intel / AMD, ПК та VPS.
* **i686 (`i686-unknown-linux-musl`):** 32-бітні x86 платформи та тонкі клієнти.
* **Апаратний FPU:** Не потрібен на MIPS/MIPSEL; розрахунки ведуться програмно завдяки `-msoft-float`.
* **Сумісність з ядрами Linux:** Бінарник зібраний із `musl libc`, яка потребує ядра **Linux 2.6.39 або новішого**. На версії 2.6.39 робота прямо не перевірялася, але має забезпечуватися стабільністю системних викликів. **Підтверджено бездоганну роботу на ядрі 3.4.103-rt119**. Ядра 4.x, 5.x та 6.x підтримуються архітектурно.

> **Автоматичні мультиплатформенні релізи:**  
> Автономні статичні релізні архіви з передрелізною верифікацією запуску (`clevnode --version` через емуляцію QEMU user-mode для 5 не-хостових архітектур і нативно для x86_64) автоматично збираються й публікуються для всіх 6 цільових архітектур у розділі GitHub Releases. Релізи також містять статичний x86_64 архів `leviculum-stampgen`.

---

### 7. Криптографічні ключі та персональна екосистема

Вузол використовує два критично важливих 64-байтних файли ключів:

1. **`identities/lblogd`** (64 байти): Постійний ключ вузла сайту NomadNet (destination `nomadnetwork` / `node`).
2. **`.reticulum/storage/transport_identity`** (64 байти): Головний ключ маршрутизатора (паспорт вузла). **Видаляти категорично заборонено.**

Обидва файли - сирі 64-байтні комбіновані приватні ключі: X25519 у байтах `0..32`, далі Ed25519 у байтах `32..64`.

#### Приклад ключа `lblogd` у Base32 (із маскуванням):
```text
WDHJGSJFCZ3E72YE6L7LQKDKW46BHA6Q56Q*************************************************RQTWUQ=
```

#### Пов'язана структура персональної адресації:
* **Крипто-паспорт (Identity Hash):** `c1cfe6b1620ff4515f48********fa8c`
* **Адреса сайту в NomadNet:** `nomad://eeccf2849599909527d4********141`
* **Персональна пошта/месенджер (LXMF):** `lxmf:bff56bcc8ec6e1b49759********16b0`

Доки ви зберігаєте один і той самий файл `lblogd`, адреса сайту та поштова адреса LXMF залишатимуться постійними на всіх ваших пристроях.

---

### 8. Налаштування мережі (`clevnode/reticulum/config`, розгортається як `.reticulum/config`)

```ini
[reticulum]
# Назва вузла в мережі.
# Якщо рядок відсутній, застосовується дефолтна назва з коду: "Clevnode" (з великої літери).
node_name = Router Node

# Дозвіл транзитної маршрутизації пакетів сторонніх вузлів.
enable_transport = yes

# Зберігати transport_identity навіть коли enable_transport = no (RNS 1.6.2+).
# static_transport_identity = yes

# Доступ до локального shared-instance IPC (абстрактний Unix-сокет \0rns/<instance_name> на Linux).
# Python RPC-утилітам (rnstatus/rnpath) додатково потрібна опційна фіча збірки `rpc`.
share_instance = yes

# TCP loopback-порт для shared-instance IPC; використовується лише на шляху AF_INET/Windows
# або при shared_instance_type = tcp (не використовується на Linux AF_UNIX).
shared_instance_port = 37428

# Періодичність збереження стану на диск у секундах (приклад конфігу: 15 хвилин; бібліотечний дефолт: 3600).
flush_interval = 900

[logging]
# Ключ сумісності парсера RNS 0-7. clevnode не викликає lev_log_set_level;
# дефолт FFI - LEV_LOG_OFF (0). Рівні FFI 0..5: OFF/ERROR/WARN/INFO/DEBUG/TRACE.
loglevel = 1

# RNS 1.6.2 / RMAP v5.0 PoW-стемпи (опційно; показані дефолтні значення).
# Вихідне стемпування ввімкнено за замовчуванням для вузлів із конфігом; перевірка на RX - опційна.
# [stamps]
# destination_cost = 23.5
# destination_value = 25.0
# pr_cost = 15.8
# pr_value = 15.8
# lr_cost = 12.5
# enforce_stamps = no
# lr_stamps_enforced = no
# stamp_destinations = yes
# stamp_prs = yes
# stamp_lrs = yes
# always_stamp_lrs = yes

[interfaces]
  # Локальний серверний інтерфейс для домашньої мережі.
  # Discovery підтримує лише TCPServerInterface, BackboneInterface та RNodeInterface.
  [[Local Wi-Fi Server]]
    type = TCPServerInterface
    enabled = yes
    listen_ip = 0.0.0.0
    listen_port = 4242
    # discoverable = yes
    # reachable_on = example.com
    # discovery_lxmf_address = <32-hex-operator-lxmf-address>
    # latitude = 47.37690
    # longitude = 8.54170
    # height = 408
    # discovery_announce_interval = 21600

  # Вихідне TCP-з'єднання з публічним хабом спільноти.
  # Невідомі INI-ключі толеруються та ігноруються парсером.
  [[WDGWars Node]]
    type = TCPClientInterface
    enabled = yes
    target_host = rns.wdgwars.pl
    target_port = 4242

  # Інтерфейс мережі I2P (ОПЦІЙНИЙ - закоментуйте, якщо I2P не потрібен).
  # SAM Bridge за замовчуванням 127.0.0.1:7656; перевизначення через I2P_SAM_ADDRESS.
  # Приймає вхідні з'єднання при connectable = yes і дзвонить до кожного запису peers.
  [[I2P Bridge Interface]]
    type = I2PInterface
    enabled = yes
    connectable = yes
    reconnect_interval = 120
    peers = wnbroeyo5kotdkq4qpitosoch4f64fiwv4uyrk7tp57w2ubthatq.b32.i2p,
            fc22dfljkpt2beq3itqjkz2k7oizuythif7aa3m73okq7mqrg66q.b32.i2p
```

---

### 9. Механіка взаємодії з I2P

#### Обробка ключів і файл `i2p_iface_<index>.i2p`:
Reticulum спілкується з I2P через локальний SAM v3 Bridge (за замовчуванням `127.0.0.1:7656`, перевизначення через `I2P_SAM_ADDRESS`). Для інтерфейсу з `connectable = yes` під час старту виконуються `HELLO VERSION` і `SESSION CREATE STYLE=STREAM ID=<nick> DESTINATION=TRANSIENT`. SAM повертає згенерований приватний ключ destination у відповіді, і вузол записує його в `.reticulum/storage/i2p/i2p_iface_<index>.i2p` (індекс - номер інтерфейсу після сортування секцій за назвою; зазвичай `0` для єдиної I2P-секції). Наступні запуски використовують збережений ключ і дають ту саму постійну адресу `.b32.i2p`. Записи `peers` породжують вихідні клієнтські під-інтерфейси. Команда `DEST GENERATE` у рантаймі не викликається; `I2PInterface` не підтримує discovery (підтримуються лише `TCPServerInterface`, `BackboneInterface` та `RNodeInterface`).

#### Шлюз клірнет <-> I2P:
При `enable_transport = yes` роутер пересилає транзитні пакети між налаштованими TCP- та I2P-інтерфейсами. Щоб вимкнути транзитне пересилання для ізоляції мереж, встановіть `enable_transport = no` (режим лише кінцевого пристрою). `mode = boundary` не є жорстким бар'єром ізоляції: транспорт не надсилає транзитні анонси лише тоді, коли вивчений шлях прийшов з інтерфейсу `Roaming`; для інших режимів `Boundary` усе одно ретранслює анонси. Поточні I2P-під-інтерфейси створюються як self-managed інтерфейси в режимі `Full` незалежно від ключа `mode`.

#### Публічні піри (`peers`):
Адреси пірів у конфігурації - це публічні хаби спільноти, їх поширення безпечне. Проте не публікуйте власну адресу `.b32.i2p`, якщо ваш вузол призначений лише для приватного користування.

---

### 10. Прогрівання мережі (Network Warm-up & Convergence)

Побудова карти мережі в Reticulum здійснюється реактивно на базі криптографічних анонсів. Під час холодного старту таблиця маршрутів порожня, а побудова тунелів I2P триває кілька хвилин. Надайте роутеру **5–15 хвилин після запуску** для первинної синхронізації та стабілізації маршрутів.

---

### 11. Складання проєкту

#### Роутери MIPS Big-Endian (`build_mips_be.sh`)

```bash
# Встановлення вимог на хості Ubuntu/Debian x86_64
sudo apt update && sudo apt install -y git curl wget gcc make tar xz-utils
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly

# Швидке інкрементальне складання (~2-3 секунди)
./build_mips_be.sh

# Складання з екстремальним стрипінгом sstrip
./build_mips_be.sh --sstrip

# Повне очищення та збирання з нуля
./build_mips_be.sh --clean
```

#### Сервери та VPS x86_64 Linux (`build_x86_64.sh`)

Повністю автоматизоване статичне збирання для 64-бітних серверів Linux та VPS (`x86_64-unknown-linux-musl`):

```bash
# Автоматизоване збирання для x86_64
./build_x86_64.sh

# Очищення та повна перезбірка
./build_x86_64.sh --clean
```

> [!IMPORTANT]
> **Оптимізація розміру бінарника:** При ручному збиранні Rust-бібліотеки через `cargo` передавайте `RUSTFLAGS="-C force-unwind-tables=no -C embed-bitcode=no"` для збірок `leviculum-ffi` (`build_x86_64.sh`, `build_mips_be.sh` і основний CI-білд релізу застосовують це автоматично). Без `-C force-unwind-tables=no` компілятор `rustc` генерує DWARF-таблиці `.eh_frame` для кожної функції, які GNU `strip` не видаляє, збільшуючи статичний бінарник (попередній замір x86_64: понад 440 КБ). Окремий CI-білд `leviculum-stampgen` навмисно не використовує `-C embed-bitcode=no` і передає лише `-C force-unwind-tables=no` (див. `.github/workflows/release.yml`).

---

### 12. Розгортання на роутері

```bash
# Перенесення бінарника та конфігурації (приклад із маскуванням)
scp -P 63*** clevnode/clevnode admin@192.168.5.***:/tmp/mnt/sda1/home/lblogd/
scp -P 63*** clevnode/reticulum/config admin@192.168.5.***:/tmp/mnt/sda1/home/lblogd/.reticulum/config
```

Скрипт служби автозапуску `/opt/etc/init.d/S90clevnode`:
```sh
#!/bin/sh
ENABLED=yes
PROG="clevnode"
DIR="/tmp/mnt/sda1/home/lblogd"
BIN="$DIR/$PROG"
LOG="$DIR/clevnode.log"

start() {
    [ "$ENABLED" != "yes" ] && return 0
    pidof "$PROG" >/dev/null && return 0
    echo -n "Starting $PROG... "
    cd "$DIR" || exit 1
    "$BIN" > "$LOG" 2>&1 &
    sleep 1
    pidof "$PROG" >/dev/null && echo "OK" || echo "FAILED"
}

stop() {
    echo -n "Stopping $PROG... "
    killall "$PROG" 2>/dev/null
    for i in 1 2; do
        sleep 1
        ! pidof "$PROG" >/dev/null && echo "OK" && return 0
    done
    killall -9 "$PROG" 2>/dev/null
    echo "Force killed"
}

case "$1" in
    start)   start ;;
    stop)    stop ;;
    restart) stop; sleep 1; start ;;
    status)  pidof "$PROG" >/dev/null && echo "Running" || echo "Stopped" ;;
    *)       echo "Usage: $0 {start|stop|restart|status}"; exit 1 ;;
esac
```

---

### 13. Обслуговування сховища (`.reticulum/storage`)

* **`transport_identity`:** Головний ключ роутера. **Не видаляти.**
* **`packet_hashlist`:** Двопоколінний кеш дедуплікації пакетів на 25 000 записів (орієнтовно ~1.2 МБ ОЗП). Самоочищується.
* **`stamps/`:** Кеш стемпів призначень (`<dest_hash_hex>.dstamp`, формат MessagePack Python RNS 1.6.2). Можна безпечно видалити; регенерується у фоні при наступному анонсі. Можна попередньо заповнити через `leviculum-stampgen`.
* **`discovery/interfaces/`:** Записи виявлених інтерфейсів; можна безпечно видалити.
* **`ratchetkeys/`:** Приватні ключі ратчетів локальних призначень (write-through). Відомі віддалені ратчети зберігаються в ОЗП.
* **`known_destinations`:** База адрес і маршрутів. Якщо на флешці бракує місця, можна скинути:
  ```sh
  /opt/etc/init.d/S90clevnode stop
  rm -f /tmp/mnt/sda1/home/lblogd/.reticulum/storage/known_destinations
  /opt/etc/init.d/S90clevnode start
  ```

---

### 14. Відмова від відповідальності

Усі шляхи до каталогів, назви та мережеві параметри є індивідуальними для конкретного тестового стенда. Інформація надається виключно в ознайомчих цілях без гарантій будь-якого роду.

---

### 15. Корисні посилання

* [Онлайн-карта топології Reticulum (Іван Сварковський)](https://reticulum-topology-map.ivansvarkovsky.workers.dev/)
* [Офіційне керівництво з інтерфейсів Reticulum](https://reticulum.network/manual/interfaces.html) [1.1.2]
* [Таблиця реалізацій стека Reticulum](https://reticulum.miraheze.org/wiki/Implementations)
* [Каталог проєктів Awesome Reticulum](https://reticulum.miraheze.org/wiki/Awesome_Reticulum)
* [Документація з Reticulum на Dead.md](https://dead.md/docs/ham/reticulum-network) [1.4.3]
* [Налаштування Reticulum через MeshChat та Yggdrasil](https://devzone.org.ua/post/reticulum-vstanovlennia-na-prykladi-meshchat-z-pidkliuchenniam-cherez-yggdrasil) [1.1.2]
* [Налаштування I2P роутера через мережу Yggdrasil](https://devzone.org.ua/post/vstanovlennia-routera-i2p-z-pidkliuchenniam-cherez-yggdrasil) [1.2.1]
* [Офіційний репозиторій Reticulum на GitHub](https://github.com/markqvist/reticulum)
* [Репозиторій ядра Leviculum на Codeberg](https://codeberg.org/Lew_Palm/Leviculum)
* [Специфікація протоколу LXMF](https://github.com/markqvist/LXMF)
* [Клієнт Sideband для LXMF](https://github.com/markqvist/sideband)
* [Статті про Reticulum на DevZone](https://devzone.org.ua/topic/tag/reticulum)

---

<a id="russian"></a>

### Высокопроизводительный автономный узел Reticulum и сервер NomadNet для встраиваемых устройств, роутеров и серверов

`clevnode` - это оптимизированный автономный гибридный монолит (чистый Си + статическая библиотека на Rust), созданный для постоянной круглосуточной работы в качестве шлюза и транзитного маршрутизатора сети Reticulum, а также легковесного сервера страниц NomadNet (Micron) на встраиваемых роутерах, микрокомпьютерах (SBC) и серверах (MIPS, MIPSEL, ARMv7, ARM64, x86_64, i686).

*Этимология:* **C-Lev-Node** = **C** (производительная Си-оболочка) + **Lev**iculum (сетевой стек) + **Node** (автономный узел). Дополнительная смысловая игра слов: **Clever Node** («Умный узел»).

#### Поддерживаемые возможности в текущей кодовой базе:
- **Полноценный стек Reticulum:** маршрутизация пакетов, установление соединений (Links), анонсы и построение путей.
- **RNS 1.6.2 (RMAP v5.0) Stamps & Discovery:** Q8.8 proof-of-work стемпы для анонсов назначений, 64-байтных запросов пути и keystamp-запросов Link, постоянный кеш `.dstamp` и обнаружение интерфейсов (interface discovery).
- **Асинхронное Rust-ядро (`leviculum`):** статически скомпилированное с `musl libc`, с глубокими низкоуровневыми оптимизациями для 32-битных встраиваемых платформ без FPU (`-msoft-float`) и полноценной поддержкой современных процессоров ARM и x86.
- **C-монолит (`clevnode.c`):** асинхронный воркер, очередь задач для обработки запросов и 16-слотовый LRU-кэш страниц с проверкой `mtime` (`index.mu` прогревается при старте).
- **Сетевые транспорты (Транспорт):** работа в качестве транзитного узла и шлюза (включая опциональный I2P-транспорт через локальный SAM v3 Bridge, по умолчанию `127.0.0.1:7656`, переопределение через `I2P_SAM_ADDRESS`).
- **NomadNet / Micron:** обслуживание легковесных страниц (запросы `/page/index.mu`) с автоматической передачей больших страниц в виде составных ресурсов (Resources) при превышении MTU.

---

### 1. Происхождение, авторство и лицензия

Проект распространяется на условиях лицензии **AGPL-3.0-or-later** (GNU Affero General Public License v3 или более поздней версии).

* **Базовый родительский проект:** [Leviculum](https://codeberg.org/Lew_Palm/leviculum)
* **Автор оригинального ядра:** Lew Palm
* **Исходный коммит родительского репозитория:** `808908b12b802e76e08b4a9067137061087a0d05`
* **Автор архитектурной адаптации и Си-монолита:** Иван Сварковский ([ivansvarkovsky@gmail.com](mailto:ivansvarkovsky@gmail.com))

> **Замечание о совместимости исходного кода:**  
> В оригинальную кодовую базу `leviculum` были внесены существенные архитектурные изменения, оптимизации и патчи для работы на 32-битных встраиваемых MIPS-процессорах без FPU. В связи с этим **исходный код ядра более не является обратно совместимым с актуальной веткой master репозитория Leviculum**. Модифицированные исходные коды Rust-ядра поставляются непосредственно в составе данного репозитория (каталог `leviculum/`) вместе с Си-оболочкой `clevnode.c` и скриптами сборки.
>
> **Актуальность исходного кода:**  
> Самые свежие и последние изменения, оптимизации памяти и патчи стабильности находятся непосредственно в исходном коде репозитория (ветка `main`). Готовые скомпилированные бинарники в релизах GitHub фиксируют контрольные версии и могут отставать от текущего состояния разработки. Для получения наилучшей производительности и самых свежих исправлений рекомендуется самостоятельная сборка из исходников с помощью `./build_mips_be.sh`.

---

### 2. Реальные показатели потребления ресурсов и длительная телеметрия

Примечание (исторический срез): Все показатели памяти, процессора и системных ресурсов в таблицах ниже измерены 2026-09-28 (сборка эпохи v0.1.2) на реальном MIPS-оборудовании - физическом роутере **ASUS RT-AC57U V3** (процессор Qualcomm Atheros QCA9563, 32-битный MIPS 74Kc 775 МГц, 128 МБ RAM, OpenWrt ath79, ядро Linux 3.4.103-rt119) под непрерывной круглосуточной нагрузкой 24/7 (20-30 пиров Reticulum, клирнет и I2P, 5 000 адресатов в базе и 18 000+ дедупликационных хешей). На v0.1.3 эти показатели не перемерялись. Строка размера исполняемого файла отражает фактические релизные артефакты v0.1.3.

#### Телеметрия непрерывной работы (исторический срез, 2026-09-28):
* **Время работы процесса `clevnode`:** 198 000 секунд (свыше 55,0 часов непрерывного исполнения).
* **Общий аптайм роутера:** 200 000 секунд (~55,6 часов).
* **Средняя утилизация CPU:** **~22.83%** под сетевой нагрузкой маршрутизации, фоновым сессиям I2P SAM и раздаче ресурсов NomadNet. Полное отсутствие зависаний и фонового перегрева ядра.
* **Надежность:** Подтверждено полное отсутствие утечек памяти, сбоев OOM (Out of Memory), аппаратных исключений `SIGBUS` и паник рантайма Rust.

| Метрика | Измеренное значение | Описание |
|:---|:---|:---|
| **Точный размер исполняемого файла (v0.1.3)** | **1.32&nbsp;&#8209;&nbsp;2.44&nbsp;MiB** | Статические бинарники со сборкой под `musl libc` по архитектурам (диапазон для всех 6 целей; точные размеры ниже) |
| **VmRSS (холодный старт)** | **3.7&nbsp;МБ** | Зафиксировано сразу после инициализации стека |
| **VmRSS (под непрерывной нагрузкой 24/7)** | **18.5&nbsp;&#8209;&nbsp;22.0&nbsp;МБ** | Стабилизированная резидентная память под нагрузкой 20-30 пиров и 5 000 узлов |
| **VmSize / VSZ (объем виртуальной памяти)** | **19.8&nbsp;&#8209;&nbsp;25.0&nbsp;МБ** | Общее виртуальное адресное пространство процесса (снижено с 33.2 МБ) |
| **VmPeak (пиковый всплеск потребления)** | **27.5&nbsp;&#8209;&nbsp;30.0&nbsp;МБ** | Максимальное значение во время периодического сброса базы (снижено с 47.8 МБ) |
| **VmSwap (использование файла подкачки)** | **0&nbsp;&#8209;&nbsp;3.5&nbsp;МБ** | Минимальное обращение к свопу под постоянной транзитной нагрузкой |

Точные размеры исполняемых файлов v0.1.3: `aarch64` 1 385 528 Б (1.32 MiB); `armv7` 1 582 700 Б (1.51 MiB); `i686` 1 776 304 Б (1.69 MiB); `x86_64` 1 874 384 Б (1.79 MiB); `mipsel` 2 554 252 Б (2.44 MiB); `mips` 2 556 856 Б (2.44 MiB).

#### Распределение потоков в операционной системе:
В системе постоянно активно **3 постоянных потока** (плюс временные сервисные задачи резолвинга DNS):
1. **Основной поток (C):** Инициализация структур, регистрация интерфейсов и главный неблокирующий цикл опроса сетевых событий (`Event Loop`).
2. **Поток воркера (C, `pthread`):** Асинхронная отправка ответов и управление очередью ресурсов на каждый Link через очередь задач (поиск страниц и упаковка MessagePack выполняются в главном цикле; стек ограничен до 128 КБ).
3. **Единый рабочий поток рантайма Tokio (Rust-ядро, `reticulum-node`):** Кооперативный планировщик для сетевого ввода-вывода сокетов, таймеров анонсов, опциональных I2P SAM-сессий и FFI-моста событий (стек ограничен до 128 КБ).

#### Интерактивная карта глобальной топологии сети:
Географическая визуализация узлов и соединений сети в реальном времени, зафиксированных данным роутером, доступна по ссылке:
* **Онлайн-карта топологии:** [https://reticulum-topology-map.ivansvarkovsky.workers.dev/](https://reticulum-topology-map.ivansvarkovsky.workers.dev/)

> **Примечание об архитектуре и границах проекта:**  
> Веб-карта служит наглядной демонстрацией телеметрии и масштаба сети, проходящей сквозь данный роутер. Внешний скрипт экспорта данных и инфраструктура Cloudflare Worker являются индивидуальными пользовательскими утилитами мониторинга и **не входят в состав и не распространяются в рамках кодовой базы этого репозитория**.

---

### 3. Минимальный комплект и требования к месту на накопителе

Для полноценной и автономной работы узла на роутере пользователю необходим минимальный комплект из **3 элементов**:

1. **Бинарный файл `clevnode`:** Сам исполняемый файл.
2. **Папка `.reticulum` с файлом `config` внутри:** Лежащая в той же директории, что и бинарник.
3. **Скрипт запуска:** (например, `/opt/etc/init.d/S90clevnode` для Entware) для автоматического старта в фоне при включении роутера.

> **Требования к объему свободного места:**  
> В условиях продолжительной работы (многомесячная маршрутизация, сохранение маршрутов, кэш дедупликации) для всех рабочих файлов узла на флешке роутера необходимо **не менее 15 МБ свободного места**.

> **Важный нюанс по именованию директорий:**  
> При сборке скрипт `build_mips_be.sh` создает дефолтный конфиг в открытой папке `clevnode/reticulum/config` для локального удобства. При переносе на роутер (в рабочую директорию, например, `/tmp/mnt/sda1/home/lblogd/`) папка должна быть переименована в скрытую **`.reticulum`** (с точкой в начале), что полностью соответствует ожиданиям бинарника и не захламляет домашний каталог.

---

### 4. Архитектурная концепция

```text
┌────────────────────────────────────────────────────────┐
│               Си-оболочка (clevnode.c)                 │
│  - Управление процессами, вызовы setsid()              │
│  - Потокобезопасная очередь задач (pthread worker)     │
│  - 16-слотовый LRU-кэш страниц (mtime, MsgPack)        │
│  - Связывание входящих запросов: Request -> Resource   │
└───────────────────────────┬────────────────────────────┘
                            │ FFI-граница (leviculum.h)
┌───────────────────────────▼────────────────────────────┐
│              Rust-ядро (libleviculum.a)                │
│  - Полный сетевой стек Reticulum (Packet, Link, Route) │
│  - Асинхронный рантайм Tokio (-Zbuild-std)             │
│  - Криптография: Curve25519, Ed25519, AES-128          │
│  - Статическая линковка musl libc (+soft-float)        │
└────────────────────────────────────────────────────────┘
```

---

### 5. Ключевые оптимизации системы

1. **Полное удаление зависимостей Bluetooth (BLE) и D-Bus:**  
   Библиотеки `bluer` и `dbus` закомментированы в `Cargo.toml`. Модуль `ble` в `interfaces/mod.rs` изолирован через `#[cfg(any())]`. Освобождено ~6.6 МБ оперативной памяти и исключен запуск трех фоновых потоков опроса шин.
2. **Исключение Serial, RNode и KISS:**  
   Зависимость `tokio-serial` отключена в `Cargo.toml`. Написан мок-модуль `tokio_serial.rs` для сохранения строгой совместимости типов в драйвере. Исключены системные прерывания на опрос TTY-портов.
3. **Лимитирование буферов логов в оперативной памяти:**  
   В `event_log.rs` внедрен кольцевой буфер с жестким лимитом в **1000 строк** на активный дескриптор. При превышении лимита старые записи вытесняются методом `buf.remove(0)`, защищая роутер от Out-of-Memory при длительной непрерывной работе.
4. **Модульная система Cargo-фич (Feature Flags):**  
   Библиотеки `clap`, `serde-pickle` и `toml` сделаны опциональными. Созданы флаги `cli`, `rpc` и `toml-config` (по умолчанию отключены, в default оставлена только компрессия). Парсер INI-конфигураций оставлен полностью функциональным.
5. **Безопасная заглушка RPC (`remote_mgmt_dummy.rs`):**  
   Оригинальный модуль `remote_mgmt.rs` изолирован флагом `#[cfg(feature = "rpc")]`. Добавлен модуль `remote_mgmt_dummy.rs`, возвращающий безопасный `None` на входящие запросы управления. Это устранило паники рантайма при сканировании ноды внешними утилитами.
6. **Оптимизация счетчиков трафика (`CounterAtomic`, Zero-Overhead):**  
   Исключены накладные расходы на блокирующие атомарные синхронизации шины памяти на 32-битной архитектуре MIPS.  
   *Важная деталь реализации:* Вырезана **только детализация трафика по физическим интерфейсам** (`lev_interface_stats_t`). При этом глобальный подсчет трафика всего узла (`lev_transport_stats`) и статистика каналов/соединений (`lev_link_stats`) продолжают полноценно функционировать внутри ядра библиотеки. В Си-коде `clevnode.c` промежуточный сбор и вывод этой статистики намеренно не производятся ради максимального снижения накладных расходов.
7. **Пошаговое логирование, демонизация и перехват сигналов:**  
   В `clevnode.c` встроен системный вызов `setsid()`: процесс отвязывается от терминала и запускается в новой независимой сессии. Обработчик `sigaction` (`SA_SIGINFO`) зарегистрирован только для `SIGTERM`; он логирует сигнал, **PID и UID процесса-отправителя** и запрашивает завершение. Сигналы `SIGINT` и `SIGPIPE` игнорируются (`SIG_IGN`), чтобы предотвратить случайное прерывание с TTY и ошибки записи при обрыве соединения.
8. **Асинхронное разрешение DNS и непрерывный запуск:**  
   - *Проблема:* Синхронный резолвинг DNS (`to_socket_addrs()`) на этапе инициализации интерфейсов (`build_client` / `driver/mod.rs`) приводил к падению всего демона с ошибкой `configuration error (-6)`, если хотя бы один удаленный пир (например, `rns.wdgwars.pl` или DDNS) был временно недоступен или сетевой стек роутера еще не поднял интернет на старте.  
   - *Решение:* Резолвинг доменных имен перенесен из этапа инициализации внутрь фонового асинхронного цикла переподключения (`tcp_client_reconnect_loop` через `tokio::net::lookup_host`).  
   - *Преимущества:*  
     - **Непрерывный запуск:** Нода гарантированно стартует всегда, поднимая все локальные и работающие интерфейсы (Wi-Fi, I2P, локальные TCP), даже при полном отсутствии интернета на роутере.  
     - **Динамическое переподключение:** Проблемные интерфейсы повторяют попытки с `reconnect_interval` (по умолчанию 5 с для первых 3 попыток, далее экспоненциальная задержка с детерминированным джиттером ±20%, ограниченная 60 с) и автоматически подключаются, как только сеть восстанавливается.  
     - **Корректная обработка смены IP (DDNS):** Так как DNS резолвится заново перед каждой попыткой соединения, узел корректно обрабатывает смену динамического IP удаленного узла (например, `zer0bitz.ddns.net`) и не зависает на старом адресе.
9. **Оптимизация структурных буферов и очередей (Memory Capping):**  
   - **Лимит кэша дедупликации пакетов (`FILE_STORAGE_PACKET_HASH_CAP`):** Снижен со 100 000 до 25 000 записей (экономия ~3.6 МБ ОЗУ относительно старого лимита; текущий двухпоколенный кеш на 25 000 записей - ориентировочно ~1.2 МБ; сохраняет историю за 2-3 часа транзита для полной защиты от петель маршрутизации).  
   - **Очереди событий FFI (`node.rs`):** Емкость очередей моста C-Rust снижена с 512/256 до `DEFAULT_CONTROL_CAP = 64` и `DEFAULT_DATA_CAP = 32`. Си-цикл немедленно вычитывает события каждые 500 мс, поэтому в очередях редко накапливается более 5-10 элементов.  
   - **Время жизни путей (`PATHFINDER_EXPIRY_SECS`):** Сокращено с 7 суток до 2 суток, а лимит тегов запросов путей (`MAX_PATH_REQUEST_TAGS`) - с 32 000 до 8 000. В динамичной сети пути старше 2 суток часто недействительны, а реактивный протокол Reticulum штатно обновляет их через `PATH_REQUEST`.  
   - **Очереди анонсов интерфейсов (`MAX_QUEUED_ANNOUNCES_PER_INTERFACE`):** Снижены с 16 384 до 512. Устраняет буферизацию тысяч устаревающих анонсов на шейпированных каналах (2% полосы).
10. **Оптимизация жизненного цикла хранилища и лимиты базы (`known_destinations` & `ratchets`):**  
    - **Ликвидация бага бесконечного омоложения:** В `storage.rs` устранен ошибочный цикл в `take_flush_snapshot`, который при периодическом сбросе (в примере конфига `flush_interval = 900` = 15 минут; библиотечный дефолт `DEFAULT_FLUSH_INTERVAL_SECS = 3600`) перезаписывал таймстампы абсолютно всех записей на текущий (`e.timestamp = now`), из-за чего адреса никогда не старели, а база раздулась до 17 368 записей (2.24 МБ).  
    - **Истинные таймстампы событий:** Таймстамп теперь фиксируется строго в момент реального приема анонса (`set_identity`), полностью соответствуя поведению эталонного Python Reticulum (`Identity.remember`).  
    - **Ликвидация слияния с диском при сбросе:** Удален устаревший вызов перечитывания диска (`kd_store.load_all()`) в `flush_off_lock`. Снапшот памяти сохраняется на диск напрямую и атомарно без воскрешения старых записей, в точном соответствии с актуальным Python Reticulum, где слияние с кэшем на диске объявлено устаревшим.  
    - **Автоматическая очистка и лимиты:** Введен лимит `MAX_KNOWN_DESTINATIONS = 5 000` и `DEFAULT_IDENTITY_CAP = 5 000` в памяти и при формировании снапшота на диск. Записи старше 30 дней автоматически вычищаются при старте и сохранении.  
    - **Хранение ратчетов в ОЗУ и защита флеш-памяти:** Публичные ратчеты из анонсов хранятся исключительно в оперативной памяти (< 500 КБ ОЗУ). Полностью отключена запись тысяч мелких файлов на накопитель, высвобождено ~37 МБ места на флешке и снижен износ накопителя на 99.9%. Собственные ключи узла надежно сохраняются на диске.
11. **Динамическая раздача страниц и горячее обновление без перезапуска (NomadNet):**  
    - **Ленивый кэш по времени модификации (`mtime`):** Контент страниц больше не фиксируется в ОЗУ намертво при старте. LRU-кэш (16 слотов) проверяет системный `stat()` при каждом реальном запросе клиента. Если файл на диске был изменен, он автоматически перечитывается на лету без перезапуска демона.  
    - **Поддержка микроблога и любых имен страниц:** Си-оболочка динамически сопоставляет любые входящие запросы в пределах префикса `/page/` (например, `/page/blog-post.mu`, `/page/about.mu`) с файлами в папке `posts/` с защитой от path-traversal.  
    - **Фоновая авторегистрация новых страниц:** Главный цикл каждые 30 секунд сканирует каталог `posts/` и автоматически регистрирует новые `.mu` файлы в ядре Reticulum без разрыва транзитных соединений.
12. **Объединение рантаймов Tokio и ликвидация лишних системных потоков:**  
    - **Ликвидация дублирующего экземпляра Tokio:** FFI-мост событий и сетевой ввод/вывод драйвера объединены в единый рантайм Tokio (`reticulum-node`). Устранен отдельный поток воркера (`tokio-runtime-w`), дублирующий epoll и лишние таймерные колеса.  
    - **Отключение фонового счетчика скорости:** Запуск потока `spawn_traffic_counter` изолирован под `#[cfg(feature = "rpc")]`, устраняя ежесекундные холостые переключения контекста процессора.  
    - **Ограничение стека воркера:** Стек рабочего потока `reticulum-node` ограничен до 128 КБ (`thread_stack_size(128 * 1024)`). Количество постоянных потоков процесса снижено до 3; в историческом срезе телеметрии от 2026-09-28 виртуальное адресное пространство (`VmSize`) упало до 19.8 - 25.0 МБ, а пиковый всплеск памяти (`VmPeak`) снизился с 47.8 МБ до ~27.5 МБ (экономия более 20 МБ пикового ОЗУ).
13. **Аппаратная оптимизация MIPS и мгновенная дедупликация пакетов:**  
    - **Разворачивание циклов Curve25519 (`opt-level = 3`):** Для пакетов `curve25519-dalek`, `ed25519-dalek` и `x25519-dalek` включена максимальная оптимизация в профиле `release`. Компилятор разворачивает 32-битную арифметику полей, ускоряя рукопожатия Link и проверку подписей на 30-40% на MIPS без FPU.  
    - **Прямой 8-байтный хешер (`FastHashBuilder`):** Стандартный SipHash-1-3 в `packet_cache` заменен на прозрачный хешер, считывающий первые 8 байт SHA-256 за 1 процессорную инструкцию. Накладные расходы CPU на дедупликацию транзитных пакетов сведены к нулю.  
    - **Вырезание мертвого кода:** Полностью удалены библиотеки регулярных выражений (`regex-automata`, `regex-syntax`) и сделан опциональным `serde_json`, сэкономив более 114 КБ размера бинарника.
14. **Усиление безопасности, статический анализ и тесты под санитизаторами:**  
    - **Защита от Path Traversal и инъекций:** Обработчик NomadNet строго валидирует входящие подпути: отклоняет последовательности обхода каталогов (`..`), прямые и обратные слеши, скрытые dotfiles (`.env`, `.git`, `.hidden.mu`) и расширения, отличные от `.mu`. Проверка границ `snprintf` исключает атаки на основе усечения путей.  
    - **Тесты ASan/UBSan:** `clevnode/test_security.c` компилируется с `-fsanitize=address,undefined` в CI (`.github/workflows/release.yml`) и проверяет валидный поиск пути, отклонение path-traversal (включая скрытые dotfiles и чрезмерно длинные входные строки), вытеснение 16-слотового LRU, горячую перезагрузку по `mtime` и очистку кеша. Полное завершение демона и живые передачи Link в тестах не покрываются.  
    - **Путь завершения процесса:** `clevnode.c` освобождает очередь задач, состояния Link, очереди ожидающих ответов и слоты LRU-кеша при завершении; CI-тесты проверяют только часть с очисткой кеша, а не полное завершение демона с активными Link.  
    - **Статический анализ:** `clevnode.c` проходит `gcc -fanalyzer -Wall -Wextra -Werror` без предупреждений (также проверено локально на текущем дереве); это инструментальная статическая проверка, а не формальное доказательство безопасности памяти.

### 5.1 Протокольные возможности RNS 1.6.2 / v0.1.3

- **Q8.8 proof-of-work стемпы для всех трёх примитивов RNS 1.6.2:**
  - Анонсы назначений: завершающий 18-байтный `0xC1` `ext_payload` (маркер + флаги + 14-байтный стемп + 2-байтный `lr_cost`), снимается/проверяется после проверки подписи Ed25519; материал стемпа - 90 байт (`dest_hash` 16 + `public_key` 64 + `name_hash` 10).
  - 64-байтные запросы пути: 16-байтный `ext_payload` (`0xC1` + флаги + 14-байтный стемп); материал стемпа - 32 байта (`dest_hash` 16 + `tag` 16).
  - X25519 keystamp запросов Link: `Link::new_outgoing_with_stamp`, `validate_link_request_keystamp`, регенерация ключа при повторной попытке и кеш `destination_lr_costs` до 4096 записей.
- **Дефолты и `[stamps]`:** стоимость назначения `23.5`, значение `25.0`, стоимость/значение запроса пути `~15.8` (Q8.8 `4045`), стоимость Link-запроса `12.5`; глобальные ограничения `STAMP_COST_CAP = 100` и `LINK_COST_CAP = 40`. Поддерживаемые ключи: `destination_cost`, `destination_value`, `pr_cost`, `pr_value`, `lr_cost`, `enforce_stamps` (алиас `stamps_enforced`), `lr_stamps_enforced` (алиас `enforce_lr_stamps`), `stamp_destinations`, `stamp_prs`, `stamp_lrs`, `always_stamp_lrs`. Исходящее стемпирование включено по умолчанию для узлов с загруженным конфигом (`stamp_destinations`, `stamp_prs`, `stamp_lrs`, `always_stamp_lrs = true`); проверка на RX - опциональна (`enforce_stamps = false`, `lr_stamps_enforced = false`). `destination_cost` также принимается в `[reticulum]`.
- **Постоянный кеш `.dstamp`:** `.reticulum/storage/stamps/<dest_hash_hex>.dstamp`, запись в формате MessagePack Python RNS 1.6.2 (`{v: 1, stamp: <14 байт>, value: <float64>, generated: <unix timestamp>}`) через `<hex>.dstamp.tmp` + `sync_all` + rename. Фоновый воркер `lev-dstamp` откладывает анонсы через `pending_stamped_announces`, использует до `min(cores, 4)` потоков и не создаёт дополнительного потока на одноядерных целях.
- **Офлайн-генератор стемпов:** `leviculum-stampgen` публикуется как `leviculum-stampgen-v0.1.3-x86_64-generic-static.zip`. Использование: `leviculum-stampgen --identity <file> --app <name> [--aspects a,b] --storage <dir> [--value 25.0] [--threads 0] [--force]` (`--help` завершается с кодом 2). Скопируйте `.dstamp` в `.reticulum/storage/stamps/` роутера до первого запуска, чтобы избежать майнинга на холодном старте на слабых CPU.
- **`static_transport_identity`:** когда `enable_transport = no` и `static_transport_identity = no`, узел использует эфемерную identity в памяти, не сохраняет `transport_identity` и автоматически отключает `discoverable` на интерфейсах.
- **Обнаружение интерфейсов:** ключи `discoverable`, `discovery_name`, `reachable_on`, `latitude`, `longitude`, `height` (алиас `altitude`), `discovery_announce_interval`, `discovery_lxmf_address` / `op_addr` (32 hex-символа, опционально `<...>`), `discovery_encrypt` и `[reticulum] network_identity` (путь к файлу identity). `discovery_announce_interval >= 300` сохраняется как секунды; значения `< 300` трактуются как минуты с минимумом 5 минут; дефолт - 6 часов. Дескрипторы discovery поддерживают только `TCPServerInterface`, `BackboneInterface` и `RNodeInterface`; остальные типы (включая `I2PInterface`) логируют предупреждение и пропускаются. Эмиссия discovery-анонсов использует `WORKBLOCK_EXPAND_ROUNDS_FAST = 0` с legacy-фолбеком на 20 раундов HKDF при приёме; ключи карты включают `0xF0` (`OP_ADDR`), `0xFA` (`PR_COST`), `0xFB` (`DST_COST`), `0xFC` (`TRANSPORT_VERS`) и `0xFD` (`TRANSPORT_IMPL`). Установка `[reticulum] transport_impl` включает метаданные `TunnelExtInfo` (`0xFD` impl, `0xFC` версия по умолчанию - версия крейта `0.8.1`, `0x01` флаг транспорта, `0xFB` `dst_cost`, `0xFA` `pr_cost`; затраты 0, если `enforce_stamps` отключён).
- **Сетевая гигиена и тюнинг цикла событий:** периодический локальный реанонс теперь каждые 4 часа (`NODE_REANNOUNCE_INTERVAL = 14400`); переподключение TCP восстанавливает IFAC, но не реанонсит локальные назначения; лимит хопов `PATHFINDER_MAX_HOPS = 128` (анонсы с post-increment hops `> 128` отбрасываются до сохранения/реброадкаста, пересылка отбрасывается при `>= 128`); повторные анонсы отбрасываются как `AnnounceReplay` с дедупликацией по таймстампу эмиссии в очереди анонсов; массовая уборка ограничена 30 секундами (`HOUSEKEEPING_INTERVAL_MS = 30_000`); принятые динамические TCP-интерфейсы наследуют bitrate/announce-cap pacing от слушателя; метаданные discovery `transport_impl`/`transport_vers` и координаты отправляются в анонсах discoverable-интерфейсов.

---

### 6. Аппаратная платформа и поддерживаемые архитектуры

Официальные автономные статические релизные архивы собираются для **6 аппаратных архитектур**; предрелизная проверка запускает `clevnode --version` через эмуляцию QEMU user-mode для 5 архитектур, отличных от хостовой, и нативно для x86_64:

* **MIPS Big-Endian (`mips-unknown-linux-musl`):** Qualcomm Atheros AR9xxx, QCA95xx, QCA55xx (таргет OpenWrt `ath79`).
* **MIPSEL Little-Endian (`mipsel-unknown-linux-musl`):** MediaTek / Ralink MT7620, MT7621, MT7628 (OpenWrt/Keenetic `ramips`).
* **ARMv7-A 32-bit (`armv7-unknown-linux-musleabihf`):** Cortex-A7/A9, Raspberry Pi 2 / Zero 2W, Orange Pi (hard-float).
* **ARM64 / AArch64 (`aarch64-unknown-linux-musl`):** Cortex-A53/A72, Raspberry Pi 3/4/5, современные ARM-роутеры и VPS.
* **x86_64 (`x86_64-unknown-linux-musl`):** 64-битные серверы Intel / AMD, ПК и VPS.
* **i686 (`i686-unknown-linux-musl`):** 32-битные платформы x86 и тонкие клиенты.
* **Аппаратный FPU:** Не требуется на MIPS/MIPSEL; вычисления проводятся программно благодаря `-msoft-float`.
* **Совместимость с ядрами Linux:**  
  Бинарный файл скомпилирован со статической библиотекой `musl libc`, минимальным системным требованием которой является ядро **Linux 2.6.39**.  
  *На ядрах 2.6.39 работа напрямую не проверялась*, однако теоретически бинарник должен запускаться на любых ядрах от 2.6.39 и новее благодаря правилу ядра Linux «never break userspace» и стабильности ABI системных вызовов.  
  **Фактически подтверждена стабильная работа на ядре 3.4.103-rt119 (ASUS RT-AC57U V3)**. На ядрах 4.x, 5.x и 6.x работа гарантируется архитектурой статической сборки.

> **Автоматические мультиплатформенные релизы:**  
> Автономные статические релизные архивы с предрелизной верификацией запуска (`clevnode --version` через QEMU user-mode для 5 архитектур, отличных от хостовой, и нативно для x86_64) автоматически собираются и публикуются для всех 6 целевых архитектур в разделе GitHub Releases. Релизы также включают статический x86_64 архив `leviculum-stampgen`.

---

### 7. Криптографические ключи и экосистема узла

В каталоге ноды используются два критически важных 64-байтных файла ключей:

1. **`identities/lblogd`** (64 байта): Постоянный ключ узла сайта NomadNet (destination `nomadnetwork` / `node`).
2. **`.reticulum/storage/transport_identity`** (64 байта): Мастер-ключ роутера (паспорт узла). **Удалять категорически запрещено.**

Оба файла представляют собой сырые 64-байтные объединённые приватные ключи: X25519 в байтах `0..32`, далее Ed25519 в байтах `32..64`.

#### Структура ключа `lblogd` в Base32 (пример с маскированием):
```text
WDHJGSJFCZ3E72YE6L7LQKDKW46BHA6Q56Q*************************************************RQTWUQ=
```

#### Связанная структура персональной адресации:
* **Единый крипто-паспорт (Identity Hash):** `c1cfe6b1620ff4515f48********fa8c`
* **Сайт в сети NomadNet на домашнем роутере:** `nomad://eeccf2849599909527d4********141`
* **Адрес личной почты и мессенджера (LXMF / Sideband / MeshChat):** `lxmf:bff56bcc8ec6e1b49759********16b0`

Пока вы сохраняете неизменным один и тот же файл ключа (`lblogd`), ваш почтовый адрес LXMF и адрес сайта в сети будут оставаться постоянными на всех ваших устройствах.

---

### 8. Конфигурация сети (`clevnode/reticulum/config`, разворачивается как `.reticulum/config`)

```ini
[reticulum]
# Имя ноды в глобальной сети.
# Если параметр не указан, применяется стандартное имя из C-кода: "Clevnode" (с большой буквы).
node_name = Router Node

# Разрешает сквозную маршрутизацию пакетов сторонних узлов (режим транзитного роутера).
enable_transport = yes

# Сохранять transport_identity даже когда enable_transport = no (RNS 1.6.2+).
# static_transport_identity = yes

# Доступ к локальному shared-instance IPC (абстрактный Unix-сокет \0rns/<instance_name> на Linux).
# Python RPC-утилитам (rnstatus/rnpath) дополнительно требуется опциональная фича сборки `rpc`.
share_instance = yes

# TCP loopback-порт для shared-instance IPC; используется только на пути AF_INET/Windows
# или при shared_instance_type = tcp (не используется на Linux AF_UNIX).
shared_instance_port = 37428

# Периодичность записи состояния на диск в секундах (пример конфига: 15 минут; библиотечный дефолт: 3600).
flush_interval = 900

[logging]
# Ключ совместимости парсера RNS 0-7. clevnode не вызывает lev_log_set_level;
# дефолт FFI - LEV_LOG_OFF (0). Уровни FFI 0..5: OFF/ERROR/WARN/INFO/DEBUG/TRACE.
loglevel = 1

# RNS 1.6.2 / RMAP v5.0 PoW-стемпы (опционально; показаны дефолтные значения).
# Исходящее стемпирование включено по умолчанию для узлов с конфигом; проверка на RX - опциональна.
# [stamps]
# destination_cost = 23.5
# destination_value = 25.0
# pr_cost = 15.8
# pr_value = 15.8
# lr_cost = 12.5
# enforce_stamps = no
# lr_stamps_enforced = no
# stamp_destinations = yes
# stamp_prs = yes
# stamp_lrs = yes
# always_stamp_lrs = yes

[interfaces]
  # Локальный серверный интерфейс для домашней сети (ПК, телефоны по Wi-Fi).
  # Discovery поддерживает только TCPServerInterface, BackboneInterface и RNodeInterface.
  [[Local Wi-Fi Server]]
    type = TCPServerInterface
    enabled = yes
    listen_ip = 0.0.0.0
    listen_port = 4242
    # discoverable = yes
    # reachable_on = example.com
    # discovery_lxmf_address = <32-hex-operator-lxmf-address>
    # latitude = 47.37690
    # longitude = 8.54170
    # height = 408
    # discovery_announce_interval = 21600

  # Исходящее постоянное TCP-подключение к публичному хабу сети Reticulum (Польша).
  # Неизвестные INI-ключи толерируются и игнорируются парсером.
  [[WDGWars Node]]
    type = TCPClientInterface
    enabled = yes
    target_host = rns.wdgwars.pl
    target_port = 4242

  # Мост в анонимную сеть I2P через локальный SAM v3 Bridge (ОПЦИОНАЛЬНЫЙ - закомментируйте, если I2P не нужен).
  # SAM Bridge по умолчанию 127.0.0.1:7656; переопределение через I2P_SAM_ADDRESS.
  # Принимает входящие при connectable = yes и подключается к каждому адресу peers.
  [[I2P Bridge Interface]]
    type = I2PInterface
    enabled = yes
    connectable = yes
    reconnect_interval = 120
    peers = wnbroeyo5kotdkq4qpitosoch4f64fiwv4uyrk7tp57w2ubthatq.b32.i2p,
            fc22dfljkpt2beq3itqjkz2k7oizuythif7aa3m73okq7mqrg66q.b32.i2p
```

---

### 9. Механика взаимодействия с I2P

#### Обработка ключей и файл `i2p_iface_<index>.i2p`:
Reticulum взаимодействует с I2P через локальный SAM v3 Bridge (по умолчанию `127.0.0.1:7656`, переопределение через `I2P_SAM_ADDRESS`). Для интерфейса с `connectable = yes` при старте выполняются `HELLO VERSION` и `SESSION CREATE STYLE=STREAM ID=<nick> DESTINATION=TRANSIENT`. SAM возвращает сгенерированный приватный ключ destination в ответе, и узел записывает его в `.reticulum/storage/i2p/i2p_iface_<index>.i2p` (индекс - номер интерфейса после сортировки секций по имени; обычно `0` для единственной I2P-секции). Последующие запуски используют сохранённый ключ и дают тот же постоянный адрес `.b32.i2p`. Записи `peers` порождают исходящие клиентские под-интерфейсы. Команда `DEST GENERATE` в рантайме не вызывается; `I2PInterface` не поддерживает discovery (поддерживаются только `TCPServerInterface`, `BackboneInterface` и `RNodeInterface`).

#### Шлюз клирнет <-> I2P:
При `enable_transport = yes` роутер пересылает транзитные пакеты между настроенными TCP- и I2P-интерфейсами. Чтобы отключить транзитную пересылку для изоляции сетей, установите `enable_transport = no` (режим только конечного узла). `mode = boundary` не является жёстким барьером изоляции: транспорт не рассылает транзитные анонсы только тогда, когда изученный путь пришёл с интерфейса `Roaming`; для остальных режимов `Boundary` всё равно ретранслирует анонсы. Текущие I2P-под-интерфейсы создаются как self-managed интерфейсы в режиме `Full` независимо от ключа `mode`.

#### Публичные пиры (`peers`):
Адреса пиров в конфигурации - это публичные хабы сообщества, делиться ими безопасно. Однако не публикуйте собственный адрес `.b32.i2p`, если ваш узел предназначен для приватного использования.

---

### 10. Концепция прогрева сети (Network Warm-up & Convergence)

Построение карты сети Reticulum происходит реактивно через анонсы (Announces). При холодном старте таблица пуста, а построение туннелей в сети I2P занимает несколько минут. Рекомендуется дать узлу **5–15 минут после старта** для завершения маршрутной сходимости перед активной передачей данных.

---

### 11. Сборка проекта и флаги компилятора

#### Роутеры MIPS Big-Endian (`build_mips_be.sh`)

Сборка полностью автоматизирована скриптом `build_mips_be.sh` на хосте **Linux x86_64**.

```bash
# Установка базовых инструментов на хосте Ubuntu/Debian
sudo apt update && sudo apt install -y git curl wget gcc make tar xz-utils
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly

# Быстрая инкрементальная сборка (~2-3 секунды)
./build_mips_be.sh

# Сборка со стриппингом секций sstrip
./build_mips_be.sh --sstrip

# Полная зачистка и пересборка с нуля
./build_mips_be.sh --clean
```

#### Серверы и VPS x86_64 Linux (`build_x86_64.sh`)

Полностью автоматизированная статическая сборка для 64-битных серверов Linux и VPS (`x86_64-unknown-linux-musl`):

```bash
# Автоматизированная сборка для x86_64
./build_x86_64.sh

# Полная зачистка и пересборка
./build_x86_64.sh --clean
```

> [!IMPORTANT]
> **Оптимизация размера бинарника:** При ручной сборке Rust-библиотеки через `cargo` передавайте `RUSTFLAGS="-C force-unwind-tables=no -C embed-bitcode=no"` для сборок `leviculum-ffi` (`build_x86_64.sh`, `build_mips_be.sh` и основной CI-билд релиза применяют это автоматически). Без `-C force-unwind-tables=no` компилятор `rustc` генерирует DWARF-таблицы `.eh_frame` для каждой функции, которые GNU `strip` не удаляет, увеличивая статический бинарник (предыдущий замер x86_64: более 440 КБ). Отдельный CI-билд `leviculum-stampgen` намеренно не использует `-C embed-bitcode=no` и передаёт только `-C force-unwind-tables=no` (см. `.github/workflows/release.yml`).

---

### 12. Развертывание на роутере

```bash
# Копирование бинарника и конфигурации (пример с маскированием)
scp -P 63*** clevnode/clevnode admin@192.168.5.***:/tmp/mnt/sda1/home/lblogd/
scp -P 63*** clevnode/reticulum/config admin@192.168.5.***:/tmp/mnt/sda1/home/lblogd/.reticulum/config
```

Служба автозапуска `/opt/etc/init.d/S90clevnode`:
```sh
#!/bin/sh
ENABLED=yes
PROG="clevnode"
DIR="/tmp/mnt/sda1/home/lblogd"
BIN="$DIR/$PROG"
LOG="$DIR/clevnode.log"

start() {
    [ "$ENABLED" != "yes" ] && return 0
    pidof "$PROG" >/dev/null && return 0
    echo -n "Starting $PROG... "
    cd "$DIR" || exit 1
    "$BIN" > "$LOG" 2>&1 &
    sleep 1
    pidof "$PROG" >/dev/null && echo "OK" || echo "FAILED"
}

stop() {
    echo -n "Stopping $PROG... "
    killall "$PROG" 2>/dev/null
    for i in 1 2; do
        sleep 1
        ! pidof "$PROG" >/dev/null && echo "OK" && return 0
    done
    killall -9 "$PROG" 2>/dev/null
    echo "Force killed"
}

case "$1" in
    start)   start ;;
    stop)    stop ;;
    restart) stop; sleep 1; start ;;
    status)  pidof "$PROG" >/dev/null && echo "Running" || echo "Stopped" ;;
    *)       echo "Usage: $0 {start|stop|restart|status}"; exit 1 ;;
esac
```

---

### 13. Обслуживание хранилища (`.reticulum/storage`)

* **`transport_identity`:** Мастер-ключ роутера. **Не удалять.**
* **`packet_hashlist`:** Двухпоколенный кеш дедупликации пакетов на 25 000 записей (ориентировочно ~1.2 МБ ОЗУ). Самоочищается.
* **`stamps/`:** Кеш стемпов назначений (`<dest_hash_hex>.dstamp`, формат MessagePack Python RNS 1.6.2). Можно безопасно удалить; регенерируется в фоне при следующем анонсе. Можно предварительно заполнить через `leviculum-stampgen`.
* **`discovery/interfaces/`:** Записи обнаруженных интерфейсов; можно безопасно удалить.
* **`ratchetkeys/`:** Приватные ключи ратчетов локальных назначений (write-through). Известные удалённые ратчеты хранятся в ОЗУ.
* **`known_destinations`:** База известных адресов и маршрутов. Если на носителе заканчивается место, файл можно безопасно удалить:
  ```sh
  /opt/etc/init.d/S90clevnode stop
  rm -f /tmp/mnt/sda1/home/lblogd/.reticulum/storage/known_destinations
  /opt/etc/init.d/S90clevnode start
  ```

---

### 14. Отказ от ответственности

Все приведенные пути к директориям, порты и имена интерфейсов являются индивидуальными примерами для тестового стенда. Информация предоставляется «как есть» исключительно для ознакомления и технических экспериментов.

---

### 15. Полезные ресурсы и документация

* [Онлайн-карта топологии Reticulum (Иван Сварковский)](https://reticulum-topology-map.ivansvarkovsky.workers.dev/)
* [Официальное руководство по интерфейсам Reticulum](https://reticulum.network/manual/interfaces.html) [1.1.2]
* [Сводная таблица реализаций Reticulum](https://reticulum.miraheze.org/wiki/Implementations)
* [Каталог проектов Awesome Reticulum](https://reticulum.miraheze.org/wiki/Awesome_Reticulum)
* [Документация по сети Reticulum на Dead.md](https://dead.md/docs/ham/reticulum-network) [1.4.3]
* [Установка Reticulum на примере MeshChat через Yggdrasil](https://devzone.org.ua/post/reticulum-vstanovlennia-na-prykladi-meshchat-z-pidkliuchenniam-cherez-yggdrasil) [1.1.2]
* [Установка I2P роутера через сеть Yggdrasil](https://devzone.org.ua/post/vstanovlennia-routera-i2p-z-pidkliuchenniam-cherez-yggdrasil) [1.2.1]
* [Официальный репозиторий Reticulum на GitHub](https://github.com/markqvist/reticulum)
* [Репозиторий ядра Leviculum на Codeberg](https://codeberg.org/Lew_Palm/Leviculum)
* [Спецификация протокола LXMF](https://github.com/markqvist/LXMF)
* [Клиент Sideband для LXMF](https://github.com/markqvist/sideband)
* [Статьи о Reticulum на DevZone](https://devzone.org.ua/topic/tag/reticulum)

---

<p align="center">
  <img src="https://github.com/user-attachments/assets/a1d02e81-4416-4552-ba2d-2a4eba0bba26" alt="clevnode" width="750">
</p>
