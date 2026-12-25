//! What a machine is made from, as its definition records it.

use crate::{
    escape,
    pm::plugin::types::{
        Firmware, GuestSystem, MachineInstaller, MachineLabel, MachineSource, MachineSpec,
    },
};

/// What a machine's source decides about its definition.
pub(super) struct Origin<'a> {
    pub(super) firmware: Firmware,
    /// The template, or the system and its CDs, as elements of `<metadata>`.
    pub(super) origin: String,
    pub(super) title: String,
    /// The CDs the machine installs from, unless it has a template.
    pub(super) installer: Option<&'a MachineInstaller>,
}

impl<'a> Origin<'a> {
    /// Reads the source of `spec`; an installer without a CD is refused.
    pub(super) fn of(spec: &'a MachineSpec) -> Result<Self, String> {
        Ok(match &spec.source {
            MachineSource::Template(template) => Self {
                firmware: template.firmware,
                origin: format!(
                    "<pm:template name='{}' digest='{}'/>",
                    escape(&template.name),
                    escape(&template.digest)
                ),
                title: format!("{}, from {}", label_name(spec.label), template.name),
                installer: None,
            },
            MachineSource::Installer(installer) => {
                let Some(first) = installer.media.first() else {
                    return Err("a machine that installs from CDs needs at least one CD".into());
                };
                let system = system_name(installer.system);
                let origin = std::iter::once(format!("<pm:system>{system}</pm:system>"))
                    .chain(installer.media.iter().map(|media| {
                        format!(
                            "<pm:media name='{}' digest='{}'/>",
                            escape(&media.name),
                            escape(&media.digest)
                        )
                    }))
                    .collect::<Vec<_>>()
                    .join("\n      ");
                Self {
                    firmware: Firmware::Uefi,
                    origin,
                    title: format!("{}, {system} from {}", label_name(spec.label), first.name),
                    installer: Some(installer),
                }
            }
        })
    }
}

pub(super) const fn label_name(label: MachineLabel) -> &'static str {
    match label {
        MachineLabel::Red => "red",
        MachineLabel::Orange => "orange",
        MachineLabel::Yellow => "yellow",
        MachineLabel::Green => "green",
        MachineLabel::Gray => "gray",
        MachineLabel::Blue => "blue",
        MachineLabel::Purple => "purple",
        MachineLabel::Black => "black",
    }
}

const fn system_name(system: GuestSystem) -> &'static str {
    match system {
        GuestSystem::Linux => "linux",
        GuestSystem::Windows => "windows",
    }
}
