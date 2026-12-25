//! Shows the guest's notifications on the host's desktop.

use std::collections::HashMap;

use dbus::Connection;
use dbus::arg::{RefArg, Variant};
use flatkvm_qemu::dbus_codegen::OrgFreedesktopNotifications;
use flatkvm_qemu::dbus_notifications::DbusNotification;
use log::debug;

/// Relay a guest notification onto the host session bus, preserving
/// flatkvm's original notification-closed tracking.
pub fn relay_dbus_notification(
    dbus_conn_path: &dbus::ConnPath<'_, &Connection>,
    app: &str,
    dn: &DbusNotification,
    enabled: bool,
    notifications: &mut HashMap<u32, u32>,
) {
    debug!("RemoteDbusNotification");
    if !enabled {
        return;
    }

    let actions: Vec<&str> = Vec::new();
    let hints: HashMap<&str, Variant<Box<dyn RefArg>>> = HashMap::new();

    match dbus_conn_path.notify(
        app,
        0,
        "",
        &dn.summary,
        &dn.body,
        actions,
        hints,
        dn.expire_timeout,
    ) {
        Ok(id) => {
            debug!("new notification id: {id}");
            notifications.insert(id, dn.id);
        }
        Err(_) => debug!("can't get notification id"),
    }
}
