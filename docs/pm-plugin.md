# flatkvm + pm machine-plugin + LosOS Desktop

**Beta quality. Not externally audited.** See "What remains unverified".

## What this fork adds

1. **Rust 2024.** Every crate (`flatkvm`, `flatkvm-pm-plugin`, `encoder`) is
   `edition = "2024"`; built on rustc ≥ 1.85 (1.99 tested). Git dependencies
   are pinned to explicit revs; committed `Cargo.lock`.
2. **A pm `machine-plugin`.** `pm-plugin/` is a separate cargo workspace
   producing `libvirt.wasm`, a drop-in replacement for pm's `libvirt`
   component. No WIT field changes vs `pm:plugin@0.1.0` `machine-plugin`;
   domain XML is extended only.
3. **Host refactor.** `flatkvm run` no longer spawns QEMU nor opens QMP. It
   creates a **per-app auto-managed machine** on libvirt (`virsh` on
   `qemu:///system`) and talks to the guest over the **vsock guest-agent
   channel** libvirt provides (`org.qemu.guest_agent.0`) plus the unchanged
   flatkvm agent channel (`org.flatkvm.port.0`, virtio-serial → host Unix
   socket). No `QemuRunner::run()`, no QMP socket, no dead QEMU-spawning code.
   App-id validation, virtio-9p shares, clipboard and D-Bus relay, and the
   agent protocol are preserved. Shutdown/teardown are invisible.
4. **waypipe-over-vsock.** No emulated screen; the machine has virtio-vsock
   and the guest streams Wayland via `waypipe --vsock -s 2:7350 server`, picked
   up by the LosOS session exactly as `nixos/modules/libvirt.nix` +
   `docs/hypervisor.md` describe. No wayland-satellite is added.
5. **Per-app auto-managed VMs.** Each Flatpak app id maps to its own
   machine `flatkvm-<app-id>`; create/start/shutdown/teardown are invisible.
   **No shared or default VM for the app path; no user-managed VMs.** All
   machine state stays on the libvirt control plane. This does **not** replace
   or modify LosOS Desktop's own shared `flatpak` machine (consumer-side,
   untouched); see the contradiction note below.

## Machine model: what "system VMs" means, and a reconciliation

* **App VMs** are per-app, auto-managed, transient machines on **system
  libvirt** (`qemu:///system`), created by this fork; QEMU itself runs as
  libvirt's user, not as an unprivileged per-app user-session QEMU child
  spawned by flatkvm. We do not spawn `qemu-system-x86_64` ourselves.
* **System VMs** are LosOS's existing system-libvirt machines (e.g. the shared
  `flatpak` service machine, `losos-guest`, `losos-boxes`, `losos-flatpak`)
  plus the system daemon `qemu:///system`. What connects through them:
  * **networking** — app VMs sit on libvirt's `default` NAT network; pm's
    label/firewall model in `nixos/modules/machine-labels.nix` applies;
  * **streaming** — virtio-vsock from app VM to the host LosOS session
    (waypipe, port 7350), identical to system VMs;
  * **services** — QEMU guest-agent on `org.qemu.guest_agent.0`
    (`losos-guest-run`), the flatkvm agent on `org.flatkvm.port.0`, and 9p
    access to `/var/lib/flatpak`.
* **Contradiction with user-session QEMU.** A later requirement reads as
  "per-app auto-managed Flatpak app VMs run as unprivileged **user-session**
  QEMU … connecting through to system-level VMs." That cannot be combined
  with the settled requirements, and LosOS evidence contradicts it:
  * `nixos/modules/libvirt.nix` loads `vhost_vsock` and runs system libvirtd;
    `docs/hypervisor.md` states **a per-user `qemu:///session` would see none
    of the machines and could not give a machine a vsock, because
    `/dev/vhost-vsock` belongs to root**. User-session QEMU would lose
    vsock + waypipe streaming.
  * waypipe-over-vsock (settled: reuse LosOS, not wayland-satellite) needs
    `<vsock>`; not available to unprivileged user-session QEMU.
  * pm's `libvirt` `machine-plugin` emits `virsh` against libvirt and pm's
    machines live in the system `default` pool; it has no user-session mode.
  * QEMU guest-agent + flatkvm agent channels *can* be user-session Unix
    sockets, but the **single-machine-plugin replacement** + LosOS system
    libvirt require system-level QEMU ownership.

  **Resolution requested:** is per-app auto-managed on **system libvirt**
  (current, Option A) acceptable, or is user-session QEMU app VMs (Option B)
  wanted, in which case settled requirements (waypipe/vsock, pm libvirt
  plugin, LosOS system libvirt) must be relaxed? We implemented Option A and
  did **not** silently rewrite; nothing is pinned. We did **not** implement a
  contradictory hybrid and did **not** claim it works.

## LosOS Desktop integration seam (consumer-side; NOT edited here)

`nixos/pkgs/pm-plugins.nix` builds pm's own plugins into
`share/pm/plugins` (`fromPm = [ "libvirt" "podman" ... ]`, `local`, encoder,
wasm32-unknown-unknown, `CARGO_BUILD_JOBS=1`, no network). To consume this
fork **without editing Desktop's other behavior**, change only the `libvirt`
source of that one component:

* Build this fork's `pm-plugin/` (separate workspace; the same two-step
  `cargo build --release --target wasm32-unknown-unknown -p flatkvm-pm-plugin`
  + `encoder`) and install its output `dist/libvirt.wasm` as
  `share/pm/plugins/libvirt.wasm` instead of building pm's `libvirt`.
* `passthru.plugins` keeps `"libvirt"` (name unchanged); nothing else in
  `pm-plugins.nix` changes; no second machine-plugin is added.
* The existing `flatpak` machine (`nixos/modules/flatpak-machine.nix`,
  `losos-flatpak`, purple label) is created by `pm machine create` through
  this same plugin and is **not** removed or renamed; non-`flatkvm-*` machines
  get no added XML.
* `nixos/modules/libvirt.nix`, `nixos/modules/machines.nix`,
  `nixos/modules/flatpak-machine.nix`, `nixos/guest/flatpak.nix` are
  unchanged.

A Nix output is provided by this fork as `packages.<system>.pm-plugin`
(installs `share/pm/plugins/libvirt.wasm`); it is **not** executed in the
lightweight checks. Rollback: drop this plugin / restore `fromPm = [ "libvirt"
... ]` (see `pm-plugin/README.md` "Rollback").

## Host entrypoint (for Desktop app launching)

Per-app app launching is **flatkvm**, not pm:

```sh
flatkvm [--user] run <APP-ID> [--cpus N] [--mem MB] [-k XKB] \
    [-n|--no-shutdown] [--no-audio] [-p|--pulse-client] [--no-network] \
    [--virgl] [-b|--clipboard auto|discrete|off] [--no-dbus-notifications] \
    [-v|--volatile] [-s|--public-share] [-d|--download]
```

* `APP-ID` is a Flatpak id; `app/branch`/`app//arch` suffixes are stripped
  and app-id validation (`flatpak info [--user] <id>`) is preserved.
* Machine `flatkvm-<app-id>` is created/started/torn down invisibly on
  system libvirt; **not** a user-visible/shared machine.
* Requires `virsh`, `qemu-img`, `qemu:///system` access (LosOS `wheel`;
  `vhost_vsock`; `LIBVIRT_DEFAULT_URI=qemu:///system`), `flatkvm-agent`
  `--vsock /dev/virtio-ports/org.flatkvm.port.0` in the guest, and waypipe in
  the guest for streaming.
* **Window streaming wiring:** no `<graphics>`/screen; `<vsock>`; guest runs
  waypipe on vsock 2:7350 → LosOS session `waypipe client`; identity by
  libvirt vsock address. flatkvm itself does not render; it drives the agent.
* pm machine management (`pm machine create|start|stop|kill|remove|list`)
  goes through the replaced `libvirt.wasm`; pm's `flatpak` machine is separate
  and consumer-side.

## GPL-3.0

flatkvm is GPL-3.0 (or-later per its headers); upstream Copyright (C)
2019 Sergio Lopez. `pm-plugin/` copies/adapts pm's `plugins/libvirt`
(**GPL-3.0-only**, Copyright pm contributors) and pm's `wit/plugin.wit`
(**GPL-3.0-only**); `encoder` is pm's GPL-3.0-only code. Copied sources retain
provenance comments. The combined work is distributed under **GPL-3.0**;
`or-later` components remain `or-later`. See `LICENSE`. No self-promotion or
session links.

## What remains unverified

This change is lightweight-checked only (`cargo fmt --all -- --check`,
`cargo check`, plugin `cargo build` + `cargo test` where toolchains exist). NOT
verified:

* **No real libvirt/KVM host run.** Generated XML and `virsh` invocation are
  code-reviewed, not executed; socket ownership of `org.flatkvm.port.0` /
  `org.qemu.guest_agent.0` under **system** libvirtd vs user permissions,
  `/run/flatkvm` creation, `qemu-img` overlay correctness, and root-disk
  writability inside the guest are untested.
* **No VM boot / agent handshake / app launch end-to-end.** flatkvm-agent
  compatibility with libvirt virtio-serial naming assumed.
* **waypipe actually streaming**; no host session `waypipe client` run; no
  LosOS Desktop integration run; no `nixos/pkgs/pm-plugins.nix` edit/run.
* **pm itself not built/run**; `libvirt.wasm` produced + component-validated
  by `encoder`, not loaded into pm; signing/trust not exercised; WIT is
  copied verbatim from pm master (re-check against the pm version Desktop
  pins). pm source says wit-bindgen **0.63**; earlier notes said 0.51.
* **No heavy toolchains** (no `wasm-tools`; used bundled `encoder`; needed
  `ld.lld` for wasm32; system `libdbus-1`/`libxcb*` dev libs for native
  linking — here satisfied with an extracted local sysroot since `sudo`
  needed a TTY; **`cargo check` itself needs those system dev libraries**).
* External `xcb v0.8.2` reports a future-incompat warning (upstream
  `rust-xcb`, pinned rev); not a current error. `flatkvm-qemu` is reused
  **unmodified** (pinned rev); its internal runner/QMP modules are no longer
  called.
* **flatkvm-template-debian is EOL buster** (unchanged); **9p host/user
  Flatpak shares** preserved for flatkvm; user-session QEMU NOT implemented
  (see contradiction).
* Original upstream flatkvm known issues (clipboard breadth, scrolling,
  Spotify, Steam first run, VirtualBox, KeePassXC, discrete clipboard) are
  unchanged in status.
