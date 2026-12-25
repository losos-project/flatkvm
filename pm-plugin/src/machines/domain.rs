//! The definition of a persistent machine: its domain XML.

mod devices;
mod origin;
mod platform;

use super::{DISK_TARGET, LABEL_NAMESPACE, volumes::POOL};
use crate::{
    escape,
    pm::plugin::types::{GuestSystem, MachineSpec},
};
use devices::{TPM, VSOCK, cds, screen};
use origin::{Origin, label_name};
use platform::{clock, features, firmware_xml};

/// The network machines are on: libvirt's own NAT network.
const NETWORK: &str = "default";

/// The machine's persistent definition.
///
/// A modern PC (q35), with UEFI unless the template boots from a BIOS, and nothing
/// a desktop guest does not use. A machine made from a template has no screen, because its windows reach the
/// host's desktop over vsock rather than through an emulated one, and no USB
/// controller, because nothing is plugged into it until its owner says so. On a
/// host with a GPU it has a GPU of its own, VirGL's, which renders its apps'
/// OpenGL on `render_node`. One that installs from CDs has a screen and a tablet to
/// show its installer with, and to show Windows' whole desktop once it is
/// installed.
pub(super) fn domain_xml(
    spec: &MachineSpec,
    disk_volume: &str,
    render_node: Option<&str>,
) -> Result<String, String> {
    if spec.arch != "x86_64" {
        return Err(format!(
            "libvirt machines on {} are not supported",
            spec.arch
        ));
    }
    let Origin {
        firmware,
        origin,
        title,
        installer,
    } = Origin::of(spec)?;
    let windows = installer.is_some_and(|installer| installer.system == GuestSystem::Windows);
    let firmware = firmware_xml(firmware);
    let (kind, cpu) = if spec.kvm {
        ("kvm", "host-passthrough")
    } else {
        ("qemu", "maximum")
    };
    let features = features(windows, spec.kvm);
    let clock = clock(windows, spec.kvm);
    let disk_boot = if installer.is_some() {
        "\n      <boot order='1'/>"
    } else {
        ""
    };
    let cds = cds(installer);
    let vsock = if windows { "" } else { VSOCK };
    let windows_devices = if windows { TPM } else { "" };
    let (screen, usb) = screen(installer.is_some(), render_node);
    Ok(format!(
        "<domain type='{kind}'>
  <name>{name}</name>
  <title>{title}</title>
  <metadata>
    <pm:machine xmlns:pm='{LABEL_NAMESPACE}'>
      <pm:label>{label}</pm:label>
      {origin}
    </pm:machine>
  </metadata>
  <memory unit='MiB'>{memory}</memory>
  <vcpu>{cpus}</vcpu>
  <os{firmware}>
    <type arch='x86_64' machine='q35'>hvm</type>
  </os>
  <features>
    {features}
  </features>
  <cpu mode='{cpu}'/>
  {clock}
  <on_poweroff>destroy</on_poweroff>
  <on_reboot>restart</on_reboot>
  <on_crash>destroy</on_crash>
  <devices>
    <disk type='volume' device='disk'>
      <!-- discard='unmap' hands what the guest frees back to the pool. -->
      <driver name='qemu' type='qcow2' discard='unmap'/>
      <source pool='{POOL}' volume='{disk}'/>
      <target dev='{DISK_TARGET}' bus='virtio'/>{disk_boot}
    </disk>{cds}
    <interface type='network'>
      <source network='{NETWORK}'/>
      <model type='virtio'/>
    </interface>
    <!-- The QEMU guest agent: how the host starts a program in the guest. -->
    <channel type='unix'>
      <target type='virtio' name='org.qemu.guest_agent.0'/>
    </channel>{vsock}{windows_devices}{screen}
    <serial type='pty'>
      <target port='0'/>
    </serial>
    <console type='pty'/>
    <rng model='virtio'>
      <backend model='random'>/dev/urandom</backend>
    </rng>
    <memballoon model='virtio'/>
    <controller type='usb' model='{usb}'/>{flatkvm}
  </devices>
</domain>
",
        name = escape(&spec.name),
        title = escape(&title),
        label = label_name(spec.label),
        memory = spec.memory_mib,
        cpus = spec.cpus,
        disk = escape(disk_volume),
        flatkvm = crate::flatkvm_9p_agent(&escape(&spec.name)),
    ))
}
