//! flatkvm
//! Copyright (C) 2019  Sergio Lopez <slp@sinrega.org>
//!
//! This program is free software: you can redistribute it and/or modify
//! it under the terms of the GNU General Public License as published by
//! the Free Software Foundation, either version 3 of the License, or
//! (at your option) any later version.
//!
//! This program is distributed in the hope that it will be useful,
//! but WITHOUT ANY WARRANTY; without even the implied warranty of
//! MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//! GNU General Public License for more details.
//!
//! You should have received a copy of the GNU General Public License
//! along with this program. If not, see <http://www.gnu.org/licenses/>.
//!
//! flatkvm: run a Flatpak app isolated inside a per-app KVM machine.
//!
//! Each Flatpak app id maps to its own auto-managed machine; creation, start,
//! shutdown and teardown happen invisibly through libvirt's control plane
//! (`qemu:///system`, through `derisk-libvirt`). No QEMU child process is spawned
//! and no QMP socket is opened here.

use std::env;
use std::fs::create_dir_all;
use std::path::Path;
use std::process::exit;

use log::debug;

use flatkvm::losos::Losos;
use flatkvm::machine;

mod cli;
mod host;
mod session;
use session::Session;

/// TODO - This should be obtained from flatpak
const FLATPAK_SYSTEM_DIR: &str = "/var/lib/flatpak";
const FLATPAK_USER_DIR: &str = ".local/share/flatpak";
const FLATPAK_APP_DIR: &str = ".var/app";

/// TODO - This should be configurable
const FLATKVM_APP_DIR: &str = ".var/flatkvm-app";
const FLATKVM_RUN_DIR: &str = ".var/run/flatkvm";
const DEFAULT_TEMPLATE: &str = "/usr/share/flatkvm/template-debian.qcow2";
const DEFAULT_TEMPLATE_DATA: &str = "/usr/share/flatkvm/template-debian-data.qcow2";

fn main() {
    env_logger::init();

    let cmd_args = cli::build_cli().get_matches();
    let home_dir = env::var("HOME").unwrap();
    let flatkvm_run_dir = format!("{home_dir}/{FLATKVM_RUN_DIR}");
    if !Path::new(&flatkvm_run_dir).exists() {
        create_dir_all(&flatkvm_run_dir).expect("can't create flatkvm run dir");
    }

    if let Some(run_args) = cmd_args.subcommand_matches("run") {
        let app =
            machine::sanitize_app_id(run_args.get_one::<String>("app").expect("missing argument"));
        // LosOS's own mode: the app is installed in the Flatpak machine,
        // not on this host, so nothing else applies to it.
        if run_args.get_flag("losos") {
            exit(Losos::run(&app));
        }
        Session::new(&cmd_args, run_args, home_dir, app).run();
    }

    debug!("Ending!");
}
