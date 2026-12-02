# flatkvm pm `machine-plugin`

A [pm](https://github.com/losos-project/pm) WebAssembly component
(`machine-plugin`, `pm:plugin@0.1.0`) that drives LosOS Desktop's libvirt
tooling, copied and adapted from pm's own `plugins/libvirt`, shipped from this
fork. **GPL-3.0.** Built as `libvirt.wasm`; it **replaces pm's own
`libvirt.wasm`** (LosOS's `nixos/pkgs/pm-plugins.nix` currently builds pm's
`fromPm = [ "libvirt" ... ]`; switch that one entry to this fork — see
`docs/pm-plugin.md`).

No WIT field is changed: it implements the same `machine-plugin` world, its
only import is `pm:plugin/host.log`, and the only program it can make pm run is
`virsh` (`launchers = ["virsh"]`). The only thing it extends is generated
libvirt domain XML. It does not remove or rename pm's libvirt behaviour, and it
does not alter LosOS Desktop's own shared `flatpak` machine; only machines
named `flatkvm-*` receive the additive flatkvm devices.

## Flatkvm additions (additive XML, `flatkvm-*` machines only)

* virtio-9p share of host `/var/lib/flatpak`, read-only, tag
  `flatkvm-flatpak-system`;
* a `org.flatkvm.port.0` virtio-serial channel (flatkvm agent protocol),
  relayed by libvirt to a host Unix socket `/run/flatkvm/<name>-agent.sock`;
* QEMU guest-agent channel `org.qemu.guest_agent.0` (LosOS `losos-guest-run`);
* virtio-vsock (`<cid auto='yes'/>`) + no emulated screen (`<video><model type='none'/>`), i.e. **waypipe-over-vsock** window streaming on vsock port
  7350 to the LosOS session, exactly as `nixos/modules/libvirt.nix` +
  `docs/hypervisor.md` describe.

## Build

```sh
# rustup target add wasm32-unknown-unknown; need ld.lld/rust-lld on PATH
./build.sh                       # -> dist/libvirt.wasm
# or, manually:
cargo build --release --target wasm32-unknown-unknown -p flatkvm-pm-plugin
cargo build --release -p encoder
./target/release/encoder \
  target/wasm32-unknown-unknown/release/flatkvm_pm_plugin.wasm dist/libvirt.wasm
```

`encoder/` is pm's thin `wit-component` wrapper; `wasm-tools component new`
produces the same output if you have it installed. Separate cargo workspace so
the flatkvm host build never pulls in wasm.

A Nix output producing `share/pm/plugins/libvirt.wasm` is exposed as
`packages.<system>.pm-plugin` (`nix/pm-plugin.nix`, flake output
`pm-plugin`); it is **not** run/built here (lightweight checks only).

## Signing & installing

```sh
cp dist/libvirt.wasm "$XDG_CONFIG_HOME/pm/plugins/libvirt.wasm"
pm trust <key>                 # trust your signing key
pm sign "$XDG_CONFIG_HOME/pm/plugins/libvirt.wasm"
# development only: pm ... --allow-unsigned-plugins
```

Install path is `$XDG_CONFIG_HOME/pm/plugins/*.wasm`, plugin name `libvirt`.
Because pm asks only the **first** machine-plugin, do not also install pm's own
`libvirt.wasm`; replace it.

## Rollback

Remove `$XDG_CONFIG_HOME/pm/plugins/libvirt.wasm` (or restore pm's own
`libvirt.wasm` from the pm flake pin) and on LosOS revert
`nixos/pkgs/pm-plugins.nix` `fromPm` entry back to `"libvirt"`. Nothing in the
generated domains changes shape, so existing machines keep working.

## Status

**Beta. Not externally audited.** Not yet run against a real libvirt host in
this change; see `docs/pm-plugin.md` "What remains unverified".
