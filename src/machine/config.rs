//! What a per-app machine is made of.

use std::path::PathBuf;

/// Which disk holds the app's data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataDisk {
    /// The per-app disk that is kept between runs.
    Persistent,
    /// A disk made for this run and removed with the machine's work directory.
    Volatile,
}

impl From<bool> for DataDisk {
    fn from(volatile: bool) -> Self {
        if volatile {
            Self::Volatile
        } else {
            Self::Persistent
        }
    }
}

/// Everything needed to define one per-app machine.
pub struct MachineConfig {
    /// libvirt domain name; sanitized app-unique name.
    pub name: String,
    /// Original Flatpak app id.
    pub app: String,
    /// Read-only root filesystem template (qcow2/raw).
    pub template: PathBuf,
    /// Persistent per-app data disk (qcow2).
    pub app_disk: PathBuf,
    /// Transient working directory for the temporary root overlay and sockets.
    pub work_dir: PathBuf,
    pub vcpu_num: u32,
    pub ram_mb: u32,
    pub network: bool,
    pub audio: bool,
    pub virgl: bool,
    /// Whether the per-app data disk outlives the machine.
    pub data: DataDisk,
    /// Path the flatkvm agent channel Unix socket is bound to.
    pub agent_sock_path: PathBuf,
    /// Path the QEMU guest-agent channel Unix socket is bound to.
    pub guest_agent_sock_path: PathBuf,
    pub flatpak_uid: u32,
}
