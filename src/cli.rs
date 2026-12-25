//! The command line: `flatkvm run` and its options.

use clap::{Arg, ArgAction, Command, crate_authors, crate_version};

/// A switch named by its long form, with an optional short one.
fn flag(name: &'static str, short: Option<char>, help: &'static str) -> Arg {
    let arg = Arg::new(name)
        .long(name)
        .help(help)
        .action(ArgAction::SetTrue);
    short.map_or(arg.clone(), |c| arg.short(c))
}

pub fn build_cli() -> Command {
    Command::new("flatkvm")
        .version(crate_version!())
        .author(crate_authors!())
        .about("Run a flatpak inside a KVM Guest.")
        .arg(flag("user", None, "Work on user installations"))
        .subcommand(
            Command::new("run")
                .about("Runs an already created flatpak KVM Guest")
                .arg(Arg::new("app").required(true))
                .arg(flag(
                    "losos",
                    None,
                    "Run the app in a copy of LosOS's Flatpak machine, with Wayland windows",
                ))
                .arg(flag("user", None, "Work on user installations"))
                .arg(
                    Arg::new("cpus")
                        .long("cpus")
                        .short('c')
                        .help("Number of vCPUs for the VM (default: 1)"),
                )
                .arg(
                    Arg::new("mem")
                        .long("mem")
                        .short('m')
                        .help("Amount of RAM in MBs for the VM (default: 1024)"),
                )
                .arg(
                    Arg::new("xkb-layout")
                        .short('k')
                        .help("XKB layout to be requested on the VM"),
                )
                .arg(flag(
                    "no-shutdown",
                    Some('n'),
                    "Don't send shutdown signal when app exits",
                ))
                .arg(flag("no-audio", None, "Disable audio emulation"))
                .arg(flag(
                    "pulse-client",
                    Some('p'),
                    "Instruct the app to act as a PulseAudio client",
                ))
                .arg(flag("no-network", None, "Disable network emulation"))
                .arg(flag("virgl", None, "Enable Virgl 3D acceleration"))
                .arg(
                    Arg::new("clipboard")
                        .long("clipboard")
                        .short('b')
                        .help("Set clipboard mode: auto (default), discrete, off"),
                )
                .arg(flag(
                    "no-dbus-notifications",
                    None,
                    "Disable D-Bus notifications",
                ))
                .arg(flag(
                    "volatile",
                    Some('v'),
                    "Use a temporary location for app data",
                ))
                .arg(flag(
                    "public-share",
                    Some('s'),
                    "Share Host's xdg-public-share directory with VM",
                ))
                .arg(flag(
                    "download",
                    Some('d'),
                    "Share Host's xdg-download directory with VM",
                )),
        )
}
