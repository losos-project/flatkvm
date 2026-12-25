//! `pm machine`: the host's persistent machines, as libvirt's.
//!
//! Every request becomes a few `virsh` commands against the default connection,
//! which on LosOS is `qemu:///system` for everyone (libvirt's `uri_default`), so the
//! machines pm makes are the ones the desktop, virsh and virt-manager see.
//!
//! # Where things go
//!
//! * A **template** is a read-only volume in the `default` storage pool, named
//!   `pm-template-<name>-<digest>.<format>`: the image's own digest is in the name,
//!   so a changed image is a new template beside the old one, and the machines on
//!   the old one keep it.
//! * A machine's **disk** is a qcow2 volume in the same pool,
//!   `pm-machine-<name>.qcow2`, backed by its template: it holds only what the
//!   machine has written.
//! * A **CD** a machine installs its system from is a read-only volume beside
//!   them, `pm-media-<name>-<digest>.iso`, shared the same way by every machine
//!   given it. Such a machine's disk starts empty, `pm-machine-<name>.qcow2` with
//!   nothing under it.
//! * The machine itself is a persistent domain called `<name>`, on the `default`
//!   network, with its [label](LABEL_NAMESPACE) and template or system in
//!   `<metadata>`, a vsock device whose address libvirt picks, and a channel for
//!   the QEMU guest agent. The vsock and the agent are how a desktop shows the
//!   guest's windows and starts programs in it; a guest that runs neither still
//!   boots. A machine that installs from CDs also has a screen, since its
//!   installer has no other way to be seen, and a Windows one has no vsock, which
//!   Windows has no use for, and instead what Windows wants of a PC: Hyper-V's
//!   enlightenments, a TPM and its clock in local time.

mod create;
mod domain;
mod volumes;

use crate::{MachineRequest, MachineStep, VIRSH, pm::plugin::types::Launch};
use create::create;

/// The XML namespace of what pm records in a machine's `<metadata>`. A desktop reads
/// the label from there to frame the machine's windows.
pub(crate) const LABEL_NAMESPACE: &str = "https://losos-project.github.io/xmlns/pm-machine/1";

/// The machine's own disk, as the guest sees it: the one `remove` deletes.
const DISK_TARGET: &str = "vda";

/// The steps that carry `request` out, on a host whose first GPU render node is
/// `render_node`, if it has a GPU.
pub fn steps(
    request: MachineRequest,
    render_node: Option<&str>,
) -> Result<Vec<MachineStep>, String> {
    Ok(match request {
        MachineRequest::Create(spec) => create(&spec, render_node)?,
        MachineRequest::List => vec![step(
            "list the machines",
            Launch {
                program: VIRSH.into(),
                args: ["list", "--all", "--title"].map(Into::into).to_vec(),
                files: Vec::new(),
            },
        )],
        MachineRequest::Start(name) => vec![MachineStep {
            unless: Some(running(&name)),
            ..step(
                &format!("start the machine {name}"),
                virsh(&["start", &name]),
            )
        }],
        MachineRequest::Stop(name) => vec![MachineStep {
            when: Some(running(&name)),
            ..step(
                &format!("ask the machine {name} to shut down"),
                virsh(&["shutdown", &name]),
            )
        }],
        MachineRequest::Kill(name) => vec![MachineStep {
            when: Some(running(&name)),
            ..step(
                &format!("power off the machine {name}"),
                virsh(&["destroy", &name]),
            )
        }],
        MachineRequest::Remove(name) => vec![
            MachineStep {
                when: Some(running(&name)),
                ..step(
                    &format!("power off the machine {name}"),
                    virsh(&["destroy", &name]),
                )
            },
            step(
                &format!("delete the machine {name} and its disk"),
                virsh(&["undefine", &name, "--nvram", "--storage", DISK_TARGET]),
            ),
        ],
    })
}

/// A step that only runs `launch`.
fn step(summary: &str, run: Launch) -> MachineStep {
    MachineStep {
        summary: summary.into(),
        run,
        when: None,
        unless: None,
        undo: None,
    }
}

fn virsh(args: &[&str]) -> Launch {
    Launch {
        program: VIRSH.into(),
        args: ["-q"]
            .into_iter()
            .chain(args.iter().copied())
            .map(Into::into)
            .collect(),
        files: Vec::new(),
    }
}

/// A probe that succeeds while `name` runs.
///
/// `virsh domjobinfo` asks about a running machine's background job and fails for a
/// machine that is not running, which makes its exit status the one plain yes or no
/// virsh gives to "is it running?": `domstate` and `domid` both succeed either way.
fn running(name: &str) -> Launch {
    virsh(&["domjobinfo", name])
}
