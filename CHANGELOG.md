# Changelog

## Unreleased

- Remove syscall paths that reported success without performing I/O, process,
  or memory operations; expose this crate as ABI metadata and errno mapping.
- Add syscall-number decoding, diagnostic names, and ABI argument counts.
- Replace scaffold documentation with the implemented API and explicit
  integration boundary; correct the documented license to GPL-3.0-or-later.
