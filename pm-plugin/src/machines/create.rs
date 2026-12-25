//! The steps that make a machine: its template or CDs installed, its disk made and
//! its domain defined.

use super::{
    domain::domain_xml,
    step, virsh,
    volumes::{POOL, format_name, install, media_volume, template_volume},
};
use crate::{
    MachineStep,
    pm::plugin::types::{Launch, LaunchFile, MachineSource, MachineSpec},
};

/// The file the definition is written to, in the step's own directory.
const DOMAIN_XML: &str = "domain.xml";

/// Install the template or CDs that are not installed, give the machine a disk,
/// and define the machine.
pub(super) fn create(
    spec: &MachineSpec,
    render_node: Option<&str>,
) -> Result<Vec<MachineStep>, String> {
    let disk_volume = format!("pm-machine-{}.qcow2", spec.name);
    let domain = domain_xml(spec, &disk_volume, render_node)?;
    let mut steps = Vec::new();
    let make_disk = match &spec.source {
        MachineSource::Template(template) => {
            let volume = template_volume(template);
            let format = format_name(template.format);
            steps.extend(install(
                &format!("the template {}", template.name),
                &volume,
                &template.image,
                template.file_size,
                format,
            ));
            virsh(&[
                "vol-create-as",
                POOL,
                &disk_volume,
                &format!("{}B", spec.disk_size),
                "--format",
                "qcow2",
                "--backing-vol",
                &volume,
                "--backing-vol-format",
                format,
            ])
        }
        MachineSource::Installer(installer) => {
            for media in &installer.media {
                steps.extend(install(
                    &format!("the CD {}", media.name),
                    &media_volume(media),
                    &media.image,
                    media.file_size,
                    "raw",
                ));
            }
            virsh(&[
                "vol-create-as",
                POOL,
                &disk_volume,
                &format!("{}B", spec.disk_size),
                "--format",
                "qcow2",
            ])
        }
    };
    steps.extend([
        MachineStep {
            undo: Some(virsh(&["vol-delete", "--pool", POOL, &disk_volume])),
            ..step(
                &format!("make the disk of the machine {}", spec.name),
                make_disk,
            )
        },
        MachineStep {
            undo: Some(virsh(&["undefine", &spec.name, "--nvram"])),
            ..step(
                &format!("define the machine {}", spec.name),
                Launch {
                    files: vec![LaunchFile {
                        name: DOMAIN_XML.into(),
                        contents: domain,
                    }],
                    ..virsh(&["define", DOMAIN_XML])
                },
            )
        },
    ]);
    Ok(steps)
}
