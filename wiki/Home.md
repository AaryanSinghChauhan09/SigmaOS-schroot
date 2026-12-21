# SigmaOS-schroot

schroot-compatible chroot config model: schroot.conf [group] sections + chroot.d/*.conf parsing, typed fields (type/location/users/groups/root-users/run-scripts/scripts), user access resolution

## Overview

`SigmaOS-schroot` — schroot-compatible chroot config model: schroot.conf [group] sections + chroot.d/*.conf parsing, typed fields (type/location/users/groups/root-users/run-scripts/scripts), user access resolution. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
