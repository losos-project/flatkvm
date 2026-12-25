//! The volumes of the storage pool: what templates and CDs are called there, and how
//! their images get into it.

use super::{step, virsh};
use crate::{
    MachineStep,
    pm::plugin::types::{DiskFormat, MachineMedia, MachineTemplate},
};

/// The storage pool templates and disks live in: the one libvirt and virt-manager
/// use when told nothing else.
pub(super) const POOL: &str = "default";

/// The steps that put `image` into the pool as `volume`, each skipped when the
/// volume is there already.
pub(super) fn install(
    what: &str,
    volume: &str,
    image: &str,
    file_size: u64,
    format: &str,
) -> [MachineStep; 3] {
    let installed = virsh(&["vol-info", "--pool", POOL, volume]);
    let forget = virsh(&["vol-delete", "--pool", POOL, volume]);
    [
        MachineStep {
            unless: Some(installed.clone()),
            undo: Some(forget.clone()),
            ..step(
                &format!("install {what}"),
                virsh(&[
                    "vol-create-as",
                    POOL,
                    volume,
                    &format!("{file_size}B"),
                    "--format",
                    format,
                ]),
            )
        },
        MachineStep {
            unless: Some(installed.clone()),
            undo: Some(forget),
            ..step(
                &format!("upload {image}"),
                virsh(&["vol-upload", "--pool", POOL, volume, image, "--sparse"]),
            )
        },
        MachineStep {
            unless: Some(installed),
            ..step(
                &format!("refresh the {POOL} pool"),
                virsh(&["pool-refresh", POOL]),
            )
        },
    ]
}

/// The template's volume name: its name, then enough of its digest that two images
/// of one name never share a volume.
pub(super) fn template_volume(template: &MachineTemplate) -> String {
    let digest: String = template.digest.chars().take(16).collect();
    format!(
        "pm-template-{}-{digest}.{}",
        template.name,
        format_name(template.format)
    )
}

/// A CD's volume name, made as a template's is.
pub(super) fn media_volume(media: &MachineMedia) -> String {
    let digest: String = media.digest.chars().take(16).collect();
    format!("pm-media-{}-{digest}.iso", media.name)
}

pub(super) const fn format_name(format: DiskFormat) -> &'static str {
    match format {
        DiskFormat::Raw => "raw",
        DiskFormat::Qcow2 => "qcow2",
    }
}
