# SigmaOS-schroot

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

## See Also

- SigmaOS-debootstrap — base-system construction
- SigmaOS-systemd — service management
- SigmaOS-nspawn — (systemd-nspawn-style containers, if present)
