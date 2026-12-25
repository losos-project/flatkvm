//! The devices that depend on what the machine is for: its CDs, how its windows reach
//! the desktop, and what only Windows needs.

use crate::{
    escape,
    machines::volumes::{POOL, media_volume},
    pm::plugin::types::MachineInstaller,
};

/// The CD drives, one for each CD; the first is booted when the disk cannot be.
pub(super) fn cds(installer: Option<&MachineInstaller>) -> String {
    installer
        .iter()
        .flat_map(|installer| installer.media.iter().enumerate())
        .map(|(index, media)| {
            let boot = if index == 0 {
                "\n      <boot order='2'/>"
            } else {
                ""
            };
            format!(
                "
    <disk type='volume' device='cdrom'>
      <driver name='qemu' type='raw'/>
      <source pool='{POOL}' volume='{volume}'/>
      <target dev='sd{letter}' bus='sata'/>
      <readonly/>{boot}
    </disk>",
                volume = escape(&media_volume(media)),
                letter = char::from(b'a' + u8::try_from(index % 26).unwrap_or(0)),
            )
        })
        .collect()
}

/// The guest's side of the desktop's windows.
pub(super) const VSOCK: &str = "
    <!-- How the guest's windows reach the host's desktop. libvirt picks the
         address, and the host knows which machine an address is from libvirt
         alone, since the guest cannot choose its own. -->
    <vsock model='virtio'>
      <cid auto='yes'/>
    </vsock>";

/// What Windows needs and no other guest is given.
pub(super) const TPM: &str = "
    <!-- Windows 11 will not install without a TPM 2.0; libvirt keeps its state
         beside the machine's and deletes it with the machine. -->
    <tpm model='tpm-crb'>
      <backend type='emulator' version='2.0'/>
    </tpm>";

/// The machine's screen or GPU, if it has either, and the model of its USB
/// controller.
pub(super) fn screen(installs: bool, render_node: Option<&str>) -> (String, &'static str) {
    if installs {
        (
            "
    <!-- The screen, shown by a viewer that attaches through libvirt, and never
         on a port. -->
    <graphics type='spice'>
      <listen type='none'/>
    </graphics>
    <!-- The SPICE agent's channel: the desktop's one clipboard reaches the
         guest through the viewer, as it reaches every other window, while
         the viewer has the keyboard. The guest tools install the agent. -->
    <channel type='spicevmc'>
      <target type='virtio' name='com.redhat.spice.0'/>
    </channel>
    <video>
      <model type='virtio' heads='1' primary='yes'/>
    </video>
    <!-- A USB tablet rather than a virtio one, which Windows Setup has no driver
         for: the pointer is where the host's is, with nothing to capture. -->
    <input type='tablet' bus='usb'/>"
                .to_owned(),
            "qemu-xhci",
        )
    } else if let Some(node) = render_node {
        (
            format!(
                "
    <!-- VirGL: the guest's OpenGL renders on the host's GPU, and its windows
         reach the desktop over vsock as GPU buffers. No screen to show, so
         egl-headless rather than SPICE, and no port. -->
    <graphics type='egl-headless'>
      <gl rendernode='{}'/>
    </graphics>
    <video>
      <model type='virtio' heads='1' primary='yes'>
        <acceleration accel3d='yes'/>
      </model>
    </video>",
                escape(node)
            ),
            "none",
        )
    } else {
        (String::new(), "none")
    }
}
