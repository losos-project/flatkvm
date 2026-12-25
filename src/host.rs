//! What a run asks the host: whether Flatpak knows the app, the keyboard layout, the
//! user's directories and uid.

use std::env;
use std::process::{Command, Stdio, exit};
use std::str::from_utf8;

use log::error;
use regex::Regex;

/// App-id validation is preserved from upstream flatkvm: we refuse to run an
/// app the local Flatpak installation does not know.
pub fn verify_flatpak_app(app: &str, usermode: bool) -> Result<(), ()> {
    let mut args = vec!["info"];

    if usermode {
        args.push("--user");
    }

    args.push(app);

    let exit_status = Command::new("flatpak")
        .args(&args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|err| {
            error!("can't execute flatpak: {err}");
            exit(-1);
        })?;

    let exit_code = exit_status.code().unwrap_or(-1);

    if exit_code == 0 { Ok(()) } else { Err(()) }
}

pub fn get_keyboard_layout() -> String {
    let output = Command::new("setxkbmap")
        .arg("-query")
        .output()
        .unwrap_or_else(|err| {
            error!("can't execute setxkbmap: {err}");
            exit(-1);
        });

    let re = Regex::new(r".*layout: +(.*)").unwrap();
    let s: String = String::from_utf8(output.stdout).unwrap();
    re.captures(&s).map_or_else(
        || "us".to_string(),
        |caps| {
            caps.get(1)
                .map_or(String::new(), |m| m.as_str().to_string())
        },
    )
}

pub fn get_xdg_directory(dir: &str) -> String {
    let output = Command::new("xdg-user-dir")
        .arg(dir)
        .output()
        .expect("can't execute xdg-user-dir");

    match from_utf8(&output.stdout) {
        Ok(p) => {
            assert!(!p.is_empty(), "Empty output from xdg-user-dir");
            p.trim_end().to_string()
        }
        Err(e) => panic!("Invalid UTF-8 sequence: {e}"),
    }
}

/// Current effective uid passed to the guest (`flatkvm_uid`).
pub fn current_uid() -> u32 {
    env::var("UID")
        .ok()
        .and_then(|u| u.parse().ok())
        .unwrap_or(1000)
}
