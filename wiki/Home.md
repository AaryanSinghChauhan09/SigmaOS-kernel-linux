# SigmaOS x86-64 syscall ABI metadata

## Role

This crate contains the syscall number table and errno mappings used by
SigmaOS's x86-64 compatibility contract. It does not execute system calls or
access process memory. It is not a bootable kernel and is not wired into the
installed system's boot or runtime path.

## API

- `Syscall::from_number(number)` returns a known syscall or `None` for an
  unknown number.
- `Syscall::name()` returns the stable lowercase name for diagnostics.
- `Syscall::argument_count()` reports the ABI argument count.
- `KernelAbi` describes architecture, ABI revision, and page size.
- `SyscallError::to_errno()` and `errno_to_str()` translate error values.

## Implementation boundary

No dispatcher is exposed. A real dispatcher needs validated user-memory
access, file descriptor ownership, process state, and concrete filesystem,
memory, and network services. Until those exist, returning success from a
syscall would falsely report that the requested operation completed.

The crate uses safe Rust only and is licensed under GPL-3.0-or-later.
