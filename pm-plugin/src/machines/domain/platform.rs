//! The PC under the guest: its firmware, its features and its clock, with what
//! Windows wants of each.

use crate::pm::plugin::types::Firmware;

/// The rest of the `<os` tag, up to its last `>`.
pub(super) const fn firmware_xml(firmware: Firmware) -> &'static str {
    match firmware {
        Firmware::Uefi => {
            " firmware='efi'>\n    <firmware>\n      <feature enabled='no' name='secure-boot'/>\n    </firmware"
        }
        Firmware::Bios => "",
    }
}

/// What `<features>` holds.
pub(super) fn features(windows: bool, kvm: bool) -> String {
    let mut features = "<acpi/>\n    <apic/>".to_owned();
    if windows && kvm {
        features.push_str(HYPERV);
    }
    features
}

/// The `<clock>`: local time for Windows, UTC for everything else.
pub(super) fn clock(windows: bool, kvm: bool) -> String {
    if windows {
        let hyperv = if kvm {
            "\n    <timer name='hypervclock' present='yes'/>"
        } else {
            ""
        };
        format!(
            "<clock offset='localtime'>{hyperv}
    <timer name='rtc' tickpolicy='catchup'/>
    <timer name='pit' tickpolicy='delay'/>
    <timer name='hpet' present='no'/>
  </clock>"
        )
    } else {
        "<clock offset='utc'/>".to_owned()
    }
}

/// The Hyper-V enlightenments a Windows guest is given under KVM: the set libvirt's
/// and virt-manager's own Windows defaults use.
const HYPERV: &str = "
    <hyperv mode='custom'>
      <relaxed state='on'/>
      <vapic state='on'/>
      <spinlocks state='on' retries='8191'/>
      <vpindex state='on'/>
      <runtime state='on'/>
      <synic state='on'/>
      <stimer state='on'/>
      <frequencies state='on'/>
      <tlbflush state='on'/>
      <ipi state='on'/>
    </hyperv>
    <vmport state='off'/>";
