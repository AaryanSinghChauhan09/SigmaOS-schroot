// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! schroot-compatible chroot configuration model.
//!
//! schroot reads `/etc/schroot/schroot.conf` (named groups) and
//! `/etc/schroot/chroot.d/*.conf` (one chroot per file, named by the file
//! stem). Files contain `key=value` lines and `[section]` headers;
//! `#` starts a comment. This module parses both layouts into typed
//! `ChrootConfig`s and answers "which chroots may this user enter".

use std::collections::BTreeMap;
use std::path::Path;

/// schroot chroot backend types (`type=` key).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ChrootType {
    /// Plain directory (schroot default).
    #[default]
    Directory,
    /// Disk image file mounted via loopback.
    File,
    /// Loop device.
    Loopback,
    /// LVM logical volume.
    Lvm,
    /// Btrfs subvolume.
    Btrfs,
    /// ZFS dataset.
    Zfs,
    /// Union filesystem mount.
    Union,
    /// Overlay mount.
    Overlay,
    /// Plain block device.
    Plain,
    /// Unknown/other type string.
    Other,
}

impl ChrootType {
    /// Parse a `type=` value (unknown → `Other`).
    pub fn parse(s: &str) -> Self {
        match s {
            "directory" => Self::Directory,
            "file" => Self::File,
            "loopback" => Self::Loopback,
            "lvm" => Self::Lvm,
            "btrfs" => Self::Btrfs,
            "zfs" => Self::Zfs,
            "union" => Self::Union,
            "overlay" => Self::Overlay,
            "plain" => Self::Plain,
            _ => Self::Other,
        }
    }
}

/// One schroot configuration (a `[section]` or a whole chroot.d file).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChrootConfig {
    /// Config name: section header or file stem.
    pub name: String,
    /// `description=` — human-readable text.
    pub description: String,
    /// `type=` — backend.
    pub chroot_type: ChrootType,
    /// `location=` — path/device/dataset the chroot lives on.
    pub location: String,
    /// `users=` — users allowed to enter.
    pub users: Vec<String>,
    /// `groups=` — groups allowed to enter.
    pub groups: Vec<String>,
    /// `root-users=` — users allowed root inside (default root).
    pub root_users: Vec<String>,
    /// `run-scripts=` — whether setup/teardown scripts run.
    pub run_scripts: bool,
    /// `script-configure=`, `script-setup=`, `script-teardown=` paths.
    pub script_configure: String,
    pub script_setup: String,
    pub script_teardown: String,
    /// `copyfiles=` — files copied into the chroot on setup.
    pub copyfiles: Vec<String>,
    /// `priority=` — ordering hint.
    pub priority: i32,
    /// `personality=` — kernel personality.
    pub personality: String,
    /// Unmodeled `key=value` pairs preserved verbatim.
    pub extra: BTreeMap<String, String>,
}

impl ChrootConfig {
    /// Whether `user` may enter this chroot (directly or via `groups`).
    /// `member_of` returns the groups `user` belongs to.
    pub fn allows_user(&self, user: &str, member_of: impl Fn(&str) -> bool) -> bool {
        if self.users.iter().any(|u| u == user) {
            return true;
        }
        self.groups.iter().any(|g| member_of(g))
    }

    /// Whether `user` gets root inside (via `root-users=`).
    pub fn allows_root(&self, user: &str, member_of: impl Fn(&str) -> bool) -> bool {
        if self.root_users.iter().any(|u| u == user) {
            return true;
        }
        self.root_users.iter().any(|g| member_of(g))
    }
}

/// Parse one schroot config file.
///
/// `name_hint` is used for configs without a `[section]` header (chroot.d
/// files are named by file stem). Returns configs keyed by name.
pub fn parse_conf(name_hint: &str, text: &str) -> Vec<ChrootConfig> {
    let mut configs: Vec<ChrootConfig> = Vec::new();
    let mut cur: Option<ChrootConfig> = None;

    let flush = |cur: &mut Option<ChrootConfig>, configs: &mut Vec<ChrootConfig>| {
        if let Some(c) = cur.take() {
            configs.push(c);
        }
    };

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            flush(&mut cur, &mut configs);
            cur = Some(ChrootConfig {
                name: line[1..line.len() - 1].trim().to_string(),
                run_scripts: true, // schroot default
                ..ChrootConfig::default()
            });
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue; // malformed line ignored
        };
        let k = k.trim().to_lowercase();
        let v = v.trim().trim_matches('"').to_string();
        if cur.is_none() {
            cur = Some(ChrootConfig {
                name: name_hint.to_string(),
                run_scripts: true,
                ..ChrootConfig::default()
            });
        }
        let c = cur.as_mut().unwrap();
        match k.as_str() {
            "description" => c.description = v,
            "type" => c.chroot_type = ChrootType::parse(&v),
            "location" => c.location = v,
            "users" => c.users = split_list(&v),
            "groups" => c.groups = split_list(&v),
            "root-users" => c.root_users = split_list(&v),
            "run-scripts" => c.run_scripts = parse_bool(&v),
            "script-configure" => c.script_configure = v,
            "script-setup" => c.script_setup = v,
            "script-teardown" => c.script_teardown = v,
            "copyfiles" => c.copyfiles = split_list(&v),
            "priority" => c.priority = v.parse().unwrap_or(0),
            "personality" => c.personality = v,
            _ => {
                c.extra.insert(k, v);
            }
        }
    }
    flush(&mut cur, &mut configs);
    configs
}

/// Parse all `*.conf` files in `dir`, keyed by file stem (chroot.d layout).
pub fn parse_chroot_d(dir: &Path) -> std::io::Result<BTreeMap<String, ChrootConfig>> {
    let mut out = BTreeMap::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("conf") {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();
        let text = std::fs::read_to_string(&path)?;
        for c in parse_conf(&name, &text) {
            out.insert(c.name.clone(), c);
        }
    }
    Ok(out)
}

/// Parse `/etc/schroot/schroot.conf`-style named groups.
pub fn parse_groups_file(text: &str) -> Vec<ChrootConfig> {
    parse_conf("", text)
}

/// Comma/space separated list (`users=a,b c` → `["a","b","c"]`).
fn split_list(v: &str) -> Vec<String> {
    v.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn parse_bool(v: &str) -> bool {
    !matches!(v, "no" | "false" | "0" | "off")
}

/// All configs a user may enter, sorted by name.
pub fn allowed_for<'a>(
    configs: &'a BTreeMap<String, ChrootConfig>,
    user: &str,
    member_of: impl Fn(&str) -> bool,
) -> Vec<&'a ChrootConfig> {
    let mut v: Vec<&ChrootConfig> = configs
        .values()
        .filter(|c| c.allows_user(user, &member_of))
        .collect();
    v.sort_by(|a, b| a.name.cmp(&b.name));
    v
}

/// Validate a config: required keys present, sane values.
pub fn validate(c: &ChrootConfig) -> Vec<String> {
    let mut problems = Vec::new();
    if c.location.is_empty() {
        problems.push(format!("{}: missing location=", c.name));
    }
    if c.description.is_empty() {
        problems.push(format!("{}: missing description=", c.name));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONF: &str = r#"
# global defaults
[stable]
description=Debian stable chroot
type=directory
location=/srv/chroot/stable
users=alice
 groups=devs
root-users=root
run-scripts=yes
script-setup=/etc/schroot/setup.d/10-setup
priority=10
personality=linux32

[testing]
description=Debian testing
type=overlay
location=/srv/chroot/testing
users=bob,carol
groups=devs
run-scripts=no
"#;

    #[test]
    fn parse_named_sections() {
        let cfgs = parse_groups_file(CONF);
        assert_eq!(cfgs.len(), 2);
        let stable = &cfgs[0];
        assert_eq!(stable.name, "stable");
        assert_eq!(stable.chroot_type, ChrootType::Directory);
        assert_eq!(stable.location, "/srv/chroot/stable");
        assert_eq!(stable.users, ["alice"]);
        assert_eq!(stable.groups, ["devs"]);
        assert!(stable.run_scripts);
        assert_eq!(stable.priority, 10);
        assert_eq!(stable.personality, "linux32");
        let testing = &cfgs[1];
        assert_eq!(testing.chroot_type, ChrootType::Overlay);
        assert_eq!(testing.users, ["bob", "carol"]);
        assert!(!testing.run_scripts);
    }

    #[test]
    fn unnamed_file_uses_hint() {
        let cfgs = parse_conf("mychroot", "type=directory\nlocation=/x\ndescription=d\n");
        assert_eq!(cfgs.len(), 1);
        assert_eq!(cfgs[0].name, "mychroot");
        assert!(cfgs[0].run_scripts); // default true
    }

    #[test]
    fn allows_user_direct_and_group() {
        let cfgs = parse_groups_file(CONF);
        let stable = &cfgs[0];
        let no_groups = |_: &str| false;
        let devs = |g: &str| g == "devs";
        assert!(stable.allows_user("alice", no_groups));
        assert!(stable.allows_user("zed", devs)); // via groups=devs
        assert!(!stable.allows_user("zed", no_groups));
        assert!(stable.allows_root("root", no_groups));
        assert!(!stable.allows_root("alice", no_groups));
    }

    #[test]
    fn allowed_for_sorted() {
        let mut map = BTreeMap::new();
        for c in parse_groups_file(CONF) {
            map.insert(c.name.clone(), c);
        }
        let devs = |g: &str| g == "devs";
        let allowed = allowed_for(&map, "zed", devs);
        assert_eq!(allowed.len(), 2); // both allow via groups=devs
        assert_eq!(allowed[0].name, "stable");
        assert_eq!(allowed[1].name, "testing");
    }

    #[test]
    fn validate_missing_keys() {
        let c = ChrootConfig {
            name: "x".into(),
            ..ChrootConfig::default()
        };
        let problems = validate(&c);
        assert!(problems.iter().any(|p| p.contains("location")));
        assert!(problems.iter().any(|p| p.contains("description")));
    }

    #[test]
    fn chroot_type_parse() {
        assert_eq!(ChrootType::parse("lvm"), ChrootType::Lvm);
        assert_eq!(ChrootType::parse("weird"), ChrootType::Other);
    }

    #[test]
    fn quoted_values_and_comments() {
        let cfgs = parse_conf(
            "q",
            "# c\ndescription=\"my chroot\"\nlocation=/x ; trailing\nusers=\"a b\"\n",
        );
        assert_eq!(cfgs[0].description, "my chroot");
        assert_eq!(cfgs[0].location, "/x ; trailing"); // ; not a comment mid-value
    }

    #[test]
    fn bool_parsing() {
        assert!(parse_bool("yes"));
        assert!(!parse_bool("no"));
        assert!(!parse_bool("false"));
        assert!(parse_bool("1"));
        assert!(!parse_bool("0"));
    }
}
