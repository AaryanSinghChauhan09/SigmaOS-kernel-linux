# SigmaOS-kernel-linux

This crate provides x86-64 syscall-number metadata and standard errno
descriptions for SigmaOS. It is not a syscall dispatcher and does not perform
file, memory, process, or network operations. It is not a bootable kernel and
is not connected to the installed system's boot or runtime path.

## API

- `Syscall::from_number` decodes a known syscall number.
- `Syscall::name` returns its stable diagnostic name.
- `Syscall::argument_count` reports the syscall ABI argument count.
- `KernelAbi` describes the target architecture, ABI revision, and page size.
- `SyscallError::to_errno` and `errno_to_str` map known errors.

An unknown syscall number returns `None`. This crate deliberately has no
dispatch API: returning success without validated user memory, process state,
or service implementations would misrepresent an operation as completed.

## Build

```sh
cargo check
```

The crate forbids unsafe code and is licensed under GPL-3.0-or-later.
