# SigmaOS-kernel-linux

**Scaffold component** — a placeholder kernel-variant slot for
Linux-compatible systems. The binary exposes a trivial `State`
machine (`start`/`stop`, `running` flag) plus a version print; it
does **not** build or boot a kernel.

The real kernel work lives in
[SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel)
(build) and
[SigmaOS-kernel-image](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel-image)
(image assembly). This repo exists so distro-compat profiles can hang
off a named variant without touching the core kernel repos.

## Library

- `State { running }` — `new()`, `start()`, `stop()` (errors on
  double-start / stop-when-stopped)

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel) — Kernel interface for SigmaOS userspace — read-only inspection: release/version, boot cmdline, loaded modules, sysctl params, feature probes (namespaces, cgroups, eBPF, io_uring, LSM)
- [SigmaOS-system-profile](https://github.com/AaryanSinghChauhan09/SigmaOS-system-profile) — system profiles
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
