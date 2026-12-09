// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! schroot — chroot configuration listing and access checks.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_schroot::{allowed_for, parse_chroot_d, parse_conf, ChrootConfig};

const USAGE: &str = "usage: schroot [options] <command> [args]\n\
\x20  list                  list configured chroots\n\
\x20  show NAME             show one chroot's config\n\
\x20  allowed USER          chroots USER may enter\n\
\x20options:\n\
\x20      --chroot-d=DIR    chroot.d directory (default /etc/schroot/chroot.d)\n\
\x20      --conf=FILE       single conf file (parsed as chroot.d-style)\n\
\x20  -h, --help            this help\n";

fn main() -> ExitCode {
    let mut chroot_d = PathBuf::from("/etc/schroot/chroot.d");
    let mut conf_file: Option<PathBuf> = None;
    let mut args: Vec<String> = Vec::new();
    for a in env::args().skip(1) {
        if let Some(v) = a.strip_prefix("--chroot-d=") {
            chroot_d = PathBuf::from(v);
        } else if let Some(v) = a.strip_prefix("--conf=") {
            conf_file = Some(PathBuf::from(v));
        } else {
            args.push(a);
        }
    }
    if args.iter().any(|a| a == "-h" || a == "--help") || args.is_empty() {
        eprint!("{USAGE}");
        return ExitCode::from(if args.is_empty() { 2 } else { 0 });
    }

    let configs: BTreeMap<String, ChrootConfig> = if let Some(f) = conf_file {
        let name = f
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("conf")
            .to_string();
        match fs::read_to_string(&f) {
            Ok(t) => parse_conf(&name, &t)
                .into_iter()
                .map(|c| (c.name.clone(), c))
                .collect(),
            Err(e) => {
                eprintln!("schroot: cannot read {}: {e}", f.display());
                return ExitCode::from(1);
            }
        }
    } else {
        match parse_chroot_d(&chroot_d) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("schroot: cannot read {}: {e}", chroot_d.display());
                return ExitCode::from(1);
            }
        }
    };

    // Membership model: env SCHROOT_GROUPS (colon list) approximates the
    // user's supplementary groups for `allowed` checks.
    let member_of = |g: &str| {
        env::var("SCHROOT_GROUPS")
            .unwrap_or_default()
            .split(':')
            .any(|x| x == g)
    };

    match args[0].as_str() {
        "list" => {
            for c in configs.values() {
                println!(
                    "{:<20} {:<10} {}",
                    c.name,
                    format!("{:?}", c.chroot_type).to_lowercase(),
                    c.description
                );
            }
            ExitCode::SUCCESS
        }
        "show" => {
            let Some(name) = args.get(1) else {
                eprintln!("schroot: show requires a name");
                return ExitCode::from(2);
            };
            match configs.get(name) {
                Some(c) => {
                    println!("name: {}", c.name);
                    println!("description: {}", c.description);
                    println!("type: {:?}", c.chroot_type);
                    println!("location: {}", c.location);
                    println!("users: {}", c.users.join(","));
                    println!("groups: {}", c.groups.join(","));
                    println!("root-users: {}", c.root_users.join(","));
                    println!("run-scripts: {}", c.run_scripts);
                    println!("priority: {}", c.priority);
                    ExitCode::SUCCESS
                }
                None => {
                    eprintln!("schroot: unknown chroot {name:?}");
                    ExitCode::from(1)
                }
            }
        }
        "allowed" => {
            let Some(user) = args.get(1) else {
                eprintln!("schroot: allowed requires a user");
                return ExitCode::from(2);
            };
            for c in allowed_for(&configs, user, member_of) {
                println!("{}", c.name);
            }
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("schroot: unknown command {other:?}");
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
