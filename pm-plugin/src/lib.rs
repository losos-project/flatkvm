//! A pm `machine-plugin` for LosOS Desktop's libvirt tooling, with flatkvm's
//! Flatpak-specific machine extensions, shipped from the flatkvm fork.
//!
//! This is a drop-in **replacement** for pm's own `libvirt` component: it is
//! installed as `$XDG_CONFIG_HOME/pm/plugins/libvirt.wasm`, replacing
//! `pm-plugins.nix`'s `fromPm = [ "libvirt" ... ]`. It speaks the exact same
//! `pm:plugin/machine-plugin@0.1.0` WIT world (copied verbatim from pm,
//! GPL-3.0-only) and changes **no WIT fields**; the only thing it extends is
//! the generated libvirt domain XML. The only import is `pm:plugin/host.log`;
//! no WASI, no filesystem, no environment, no network.
//!
//! Copied and adapted from pm's `plugins/libvirt` (GPL-3.0-only); combined
//! work distributed under GPL-3.0. See README.
//!
//! Flatkvm additions, applied to per-app machines whose name starts with
//! `flatkvm-`, are purely additive XML:
//!   * virtio-9p share of the host `/var/lib/flatpak` (read-only) for Flatpak,
//!   * a `org.flatkvm.port.0` virtio-serial channel (flatkvm agent protocol),
//!     relayed by libvirt to a host Unix socket,
//!   * the QEMU guest-agent channel is already present; vsock + waypipe
//!     (no emulated screen) for LosOS window streaming is already present.
//!
//! It does NOT remove or rename any pm behaviour, and it does NOT touch
//! LosOS Desktop's own shared `flatpak` machine (name `flatpak`); only
//! machines pm creates on this plugin and named `flatkvm-*` get extras.

wit_bindgen::generate!({ path: "wit", world: "machine-plugin" });

pub mod machines;

use pm::plugin::types::LaunchFile;

struct FlatkvmLibvirt;

/// The program the plugin launches; the only one in `launchers`.
const VIRSH: &str = "virsh";

/// The file name the domain definition is written under.
const DOMAIN_XML: &str = "domain.xml";

/// virtio-serial port name for the flatkvm agent protocol.
const FLATKVM_AGENT_CHANNEL: &str = "org.flatkvm.port.0";

/// QEMU guest-agent channel name.
const GUEST_AGENT_CHANNEL: &str = "org.qemu.guest_agent.0";

impl Guest for FlatkvmLibvirt {
    fn describe() -> Manifest {
        Manifest {
            name: "libvirt".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            summary: "LosOS libvirt machine management, with flatkvm Flatpak 9p + agent-channel extensions; replaces pm's libvirt".into(),
            hooks: Vec::new(),
            grants_at_most: Vec::new(),
            source_extensions: Vec::new(),
            symbols: Vec::new(),
        }
    }

    fn classify_command(_command: String) -> Option<Verdict> {
        None
    }

    fn scan_source(_file: SourceFile) -> Vec<Grant> {
        Vec::new()
    }

    fn launchers() -> Vec<String> {
        vec![VIRSH.into()]
    }

    fn machine_plan(
        request: MachineRequest,
        place: MachinePlace,
    ) -> Result<Vec<MachineStep>, String> {
        machines::steps(request, place.render_node.as_deref())
    }

    fn launch_machine(machine: Machine) -> Result<Option<Launch>, String> {
        let domain = domain_xml(&machine);
        Ok(Some(Launch {
            program: VIRSH.into(),
            args: vec![
                "-q".into(),
                "create".into(),
                "--console".into(),
                "--autodestroy".into(),
                format!("{}/{DOMAIN_XML}", machine.directory),
            ],
            files: vec![LaunchFile {
                name: DOMAIN_XML.into(),
                contents: domain,
            }],
        }))
    }
}

/// The transient domain the machine runs as. Identical to pm's libvirt
/// transient domain, plus [`flatkvm_devices`] when `machine.name` starts with
/// `flatkvm-`.
fn domain_xml(machine: &Machine) -> String {
    let (kind, cpu) = if machine.kvm {
        ("kvm", "\n  <cpu mode='host-passthrough'/>")
    } else {
        ("qemu", "")
    };
    let flatkvm = flatkvm_9p_agent(&machine.name);
    format!(
        "<domain type='{kind}'>
  <name>{name}</name>
  <title>{title}</title>
  <memory unit='MiB'>{memory}</memory>
  <vcpu>{cpus}</vcpu>
  <os>
    <type arch='x86_64' machine='pc'>hvm</type>
    <kernel>{kernel}</kernel>
    <initrd>{initramfs}</initrd>
    <cmdline>{cmdline}</cmdline>
  </os>
  <features>
    <acpi/>
  </features>{cpu}
  <on_poweroff>destroy</on_poweroff>
  <on_reboot>destroy</on_reboot>
  <on_crash>destroy</on_crash>
  <devices>
    <serial type='pty'>
      <target port='0'/>
    </serial>
    <serial type='unix'>
      <source mode='connect' path='{status}'/>
      <target port='1'/>
    </serial>
    <controller type='usb' model='none'/>
    <memballoon model='none'/>
    <channel type='unix'>
      <target type='virtio' name='{GUEST_AGENT_CHANNEL}'/>
    </channel>
    <vsock model='virtio'>
      <cid auto='yes'/>
    </vsock>
    <video>
      <model type='none'/>
    </video>{flatkvm}
  </devices>
</domain>
",
        name = escape(&machine.name),
        title = escape(&machine.title),
        memory = machine.memory_mib,
        cpus = machine.cpus,
        kernel = escape(&machine.kernel),
        initramfs = escape(&machine.initramfs),
        cmdline = escape(&machine.cmdline),
        status = escape(&machine.status_socket),
    )
}

/// Flatkvm-specific additive devices (9p + agent), only for `flatkvm-*` machines.
pub(crate) fn flatkvm_9p_agent(name: &str) -> String {
    if !name.starts_with("flatkvm-") {
        return String::new();
    }
    let escaped = escape(name);
    format!(
        "
    <!-- flatkvm: Flatpak system dir, read-only, over virtio-9p -->
    <filesystem type='mount' accessmode='passthrough'>
      <source dir='/var/lib/flatpak'/>
      <target dir='flatkvm-flatpak-system'/>
      <readonly/>
    </filesystem>
    <!-- flatkvm: agent protocol channel relayed to a host Unix socket -->
    <channel type='unix'>
      <source mode='bind' path='/run/flatkvm/{escaped}-agent.sock'/>
      <target type='virtio' name='{FLATKVM_AGENT_CHANNEL}'/>
    </channel>
"
    )
}

/// `text` as XML character data or a single-quoted attribute value.
pub(crate) fn escape(text: &str) -> String {
    text.chars()
        .fold(String::with_capacity(text.len()), |mut out, c| {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '\'' => out.push_str("&apos;"),
                '"' => out.push_str("&quot;"),
                c => out.push(c),
            }
            out
        })
}

export!(FlatkvmLibvirt);
