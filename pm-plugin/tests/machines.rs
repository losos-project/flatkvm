//! Repository-level tests for machine-plan domain XML (no inline tests).

use flatkvm_pm_plugin::machines;
use flatkvm_pm_plugin::pm::plugin::types::{
    DiskFormat, Firmware, MachineLabel, MachineRequest, MachineSource, MachineSpec, MachineTemplate,
};

fn spec(name: &str, template: &str) -> MachineSpec {
    MachineSpec {
        name: name.into(),
        label: MachineLabel::Blue,
        source: MachineSource::Template(MachineTemplate {
            name: template.into(),
            digest: "0123456789abcdef".repeat(4),
            image: "/usr/share/losos/machines/x.qcow2".into(),
            format: DiskFormat::Qcow2,
            file_size: 1 << 30,
            disk_size: 8 << 30,
            firmware: Firmware::Uefi,
        }),
        disk_size: 32 << 30,
        memory_mib: 2048,
        cpus: 2,
        kvm: true,
        arch: "x86_64".into(),
    }
}

fn create_xml(spec: MachineSpec) -> String {
    let steps = machines::steps(MachineRequest::Create(spec), None).unwrap();
    let define = steps.last().unwrap();
    define.run.files[0].contents.clone()
}

#[test]
fn launchers_are_virsh_only() {
    assert_eq!(
        machines::steps(MachineRequest::List, None).unwrap().len(),
        1
    );
}

#[test]
fn base_pm_libvirt_behaviour_preserved() {
    let xml = create_xml(spec("work", "losos-guest"));
    assert!(xml.contains("name='org.qemu.guest_agent.0'"));
    assert!(xml.contains("<vsock model='virtio'>"));
    assert!(xml.contains("<cid auto='yes'/>"));
    assert!(xml.contains("<os firmware='efi'>"));
    assert!(xml.contains("<pm:label>blue</pm:label>"));
    assert!(xml.contains("<source network='default'/>"));
}

#[test]
fn flatkvm_machine_gets_9p_and_agent_channel() {
    let xml = create_xml(spec("flatkvm-org.mozilla.Firefox", "losos-flatpak"));
    assert!(xml.contains("<filesystem type='mount' accessmode='passthrough'>"));
    assert!(xml.contains("<source dir='/var/lib/flatpak'/>"));
    assert!(xml.contains("<target dir='flatkvm-flatpak-system'/>"));
    assert!(xml.contains("name='org.flatkvm.port.0'"));
    assert!(xml.contains("name='org.qemu.guest_agent.0'"));
    assert!(xml.contains("<vsock model='virtio'>"));
}

#[test]
fn non_flatkvm_machine_is_untouched() {
    let xml = create_xml(spec("flatpak", "losos-flatpak"));
    assert!(!xml.contains("org.flatkvm.port.0"));
    assert!(!xml.contains("flatkvm-flatpak-system"));
    assert!(!xml.contains("<name>flatpak</name>flatkvm"));
    assert!(xml.contains("<name>flatpak</name>"));
}
