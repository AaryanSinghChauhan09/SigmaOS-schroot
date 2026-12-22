# SigmaOS-schroot Component Wiki

schroot-compatible chroot config model: schroot.conf [group] sections + chroot.d/*.conf parsing, typed fields (type/location/users/groups/root-users/run-scripts/scripts), user access resolution

## Overview

SigmaOS-schroot is a SigmaOS component. **Kind:** library · **Category:** system

**Provides:** `schroot`, `sigmaos-schroot`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** stable

**Test evidence:** cargo test: 8 unit tests green; clippy -D warnings clean; fmt clean

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** session command construction (schroot -c ... -- cmd); union/overlay mount planning; script hook ordering

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
