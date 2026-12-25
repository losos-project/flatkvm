//! An app's id, and the name of its machine on libvirt.

/// Flatpak app id with any branch/arch suffix (`app/branch`, `app//arch`)
/// stripped; app-id validation itself is done separately against Flatpak.
#[must_use]
pub fn sanitize_app_id(appname: &str) -> String {
    match appname.find('/') {
        Some(i) => appname[..i].to_string(),
        None => appname.to_string(),
    }
}

/// libvirt domain name for a per-app machine: `flatkvm-` + sanitized app id.
#[must_use]
pub fn domain_name(app: &str) -> String {
    let mut out = String::from("flatkvm-");
    for c in app.chars() {
        if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' {
            out.push(c);
        } else {
            out.push('-');
        }
    }
    out
}
