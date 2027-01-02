# SigmaOS-schroot

schroot-compatible chroot config model: schroot.conf [group] sections + chroot.d/*.conf parsing, typed fields (type/location/users/groups/root-users/run-scripts/scripts), user access resolution

**Status:** Stable · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `schroot`, `sigmaos-schroot`
- **Depends on:** none declared
- **Test evidence:** `cargo test: 8 unit tests green; clippy -D warnings clean; fmt clean`
- **Next milestone:** session command construction (schroot -c ... -- cmd); union/overlay mount planning; script hook ordering

## Overview

Category: system
Kind: library
Language: Rust

`schroot`-compatible chroot configuration model. Parses
`/etc/schroot/schroot.conf` named `[group]` sections and
`/etc/schroot/chroot.d/*.conf` files (`key=value`, `#` comments) into
typed `ChrootConfig`s — `type=` backend (directory/file/loopback/lvm/
btrfs/zfs/union/overlay/plain), `location=`, `users=`/`groups=`/
`root-users=` access lists, `run-scripts=` and script paths, `copyfiles`,
`priority`, `personality` — and resolves which chroots a user may enter.

## Usage

```sh
schroot list                       # all configured chroots
schroot show NAME                  # one config
schroot allowed USER               # chroots USER may enter
```

Options: `--chroot-d=DIR`, `--conf=FILE`. Group membership for `allowed`
comes from `SCHROOT_GROUPS` (colon-separated).

## Library

`parse_conf`, `parse_groups_file`, `parse_chroot_d`, `allowed_for`,
`validate`, `ChrootConfig::allows_user`/`allows_root`.

## What's next

- Declared next milestone: session command construction (schroot -c ... -- cmd); union/overlay mount planning; script hook ordering
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- SigmaOS-debootstrap — base-system construction
- SigmaOS-systemd — service management
- SigmaOS-nspawn — (systemd-nspawn-style containers, if present)

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-schroot)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
