#![forbid(unsafe_code)]
#![deny(clippy::all)]

//! x86-64 syscall ABI metadata and errno mapping for SigmaOS.

use std::fmt;

// ---------------------------------------------------------------------------
// Syscall enum
// ---------------------------------------------------------------------------

/// x86-64 system-call numbers exposed by the SigmaOS compatibility ABI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u64)]
pub enum Syscall {
    Read = 0,
    Write = 1,
    Open = 2,
    Close = 3,
    Stat = 4,
    Fstat = 5,
    Mmap = 9,
    Munmap = 11,
    Brk = 12,
    Getpid = 39,
    Socket = 41,
    Connect = 42,
    Accept = 43,
    Sendto = 44,
    Recvfrom = 45,
    Fork = 57,
    Execve = 59,
    Exit = 60,
    Wait4 = 61,
    Kill = 62,
    Getuid = 102,
}

impl Syscall {
    /// Resolve a syscall number. Unknown numbers remain distinct from
    /// recognized operations that SigmaOS has not implemented yet.
    pub const fn from_number(number: u64) -> Option<Self> {
        Some(match number {
            0 => Self::Read,
            1 => Self::Write,
            2 => Self::Open,
            3 => Self::Close,
            4 => Self::Stat,
            5 => Self::Fstat,
            9 => Self::Mmap,
            11 => Self::Munmap,
            12 => Self::Brk,
            39 => Self::Getpid,
            41 => Self::Socket,
            42 => Self::Connect,
            43 => Self::Accept,
            44 => Self::Sendto,
            45 => Self::Recvfrom,
            57 => Self::Fork,
            59 => Self::Execve,
            60 => Self::Exit,
            61 => Self::Wait4,
            62 => Self::Kill,
            102 => Self::Getuid,
            _ => return None,
        })
    }

    /// Return the stable ABI name used in diagnostics and metadata output.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Open => "open",
            Self::Close => "close",
            Self::Stat => "stat",
            Self::Fstat => "fstat",
            Self::Mmap => "mmap",
            Self::Munmap => "munmap",
            Self::Brk => "brk",
            Self::Getpid => "getpid",
            Self::Socket => "socket",
            Self::Connect => "connect",
            Self::Accept => "accept",
            Self::Sendto => "sendto",
            Self::Recvfrom => "recvfrom",
            Self::Fork => "fork",
            Self::Execve => "execve",
            Self::Exit => "exit",
            Self::Wait4 => "wait4",
            Self::Kill => "kill",
            Self::Getuid => "getuid",
        }
    }

    /// Number of arguments in the x86-64 syscall ABI signature.
    pub const fn argument_count(self) -> usize {
        match self {
            Self::Read | Self::Write => 3,
            Self::Open | Self::Socket | Self::Connect | Self::Accept => 3,
            Self::Close | Self::Brk | Self::Exit => 1,
            Self::Stat | Self::Fstat | Self::Munmap | Self::Kill => 2,
            Self::Mmap | Self::Sendto | Self::Recvfrom => 6,
            Self::Execve => 3,
            Self::Wait4 => 4,
            Self::Getpid | Self::Fork | Self::Getuid => 0,
        }
    }
}

// ---------------------------------------------------------------------------
// SyscallError
// ---------------------------------------------------------------------------

/// Typed syscall errors and their corresponding standard errno values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyscallError {
    PermissionDenied,
    NoSuchFile,
    InvalidArgument,
    OutOfMemory,
    Interrupted,
    TryAgain,
    NotSupported,
}

impl SyscallError {
    /// Convert this error to the corresponding POSIX errno integer.
    pub fn to_errno(self) -> i32 {
        match self {
            Self::PermissionDenied => 13, // EACCES
            Self::NoSuchFile => 2,        // ENOENT
            Self::InvalidArgument => 22,  // EINVAL
            Self::OutOfMemory => 12,      // ENOMEM
            Self::Interrupted => 4,       // EINTR
            Self::TryAgain => 11,         // EAGAIN
            Self::NotSupported => 38,     // ENOSYS
        }
    }
}

impl fmt::Display for SyscallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "errno {}: {:?}", self.to_errno(), self)
    }
}

// ---------------------------------------------------------------------------
// KernelAbi
// ---------------------------------------------------------------------------

/// Describes the ABI version and architecture contract.
///
/// This metadata type does not execute syscalls or access process memory.
#[derive(Debug)]
pub struct KernelAbi {
    /// Target architecture string.
    pub arch: &'static str,
    /// ABI version number.
    pub abi_version: u32,
    /// System page size in bytes.
    pub page_size: usize,
}

impl Default for KernelAbi {
    fn default() -> Self {
        Self {
            arch: "x86_64",
            abi_version: 5,
            page_size: 4096,
        }
    }
}

impl KernelAbi {
    /// Create a new `KernelAbi` with default x86-64 constants.
    pub fn new() -> Self {
        Self::default()
    }
}

// ---------------------------------------------------------------------------
// errno helpers
// ---------------------------------------------------------------------------

/// Return a human-readable description for a POSIX errno value.
pub fn errno_to_str(errno: i32) -> &'static str {
    match errno {
        1 => "EPERM: Operation not permitted",
        2 => "ENOENT: No such file or directory",
        4 => "EINTR: Interrupted system call",
        9 => "EBADF: Bad file descriptor",
        11 => "EAGAIN: Resource temporarily unavailable",
        12 => "ENOMEM: Out of memory",
        13 => "EACCES: Permission denied",
        14 => "EFAULT: Bad address",
        17 => "EEXIST: File exists",
        22 => "EINVAL: Invalid argument",
        28 => "ENOSPC: No space left on device",
        32 => "EPIPE: Broken pipe",
        38 => "ENOSYS: Function not implemented",
        _ => "Unknown errno",
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // Helper to build a default ABI instance
    fn abi() -> KernelAbi {
        KernelAbi::new()
    }

    // --- AAA Test 1: SyscallError converts to correct errno values ---
    #[test]
    fn test_error_to_errno_values() {
        // Arrange / Act / Assert (table-driven)
        assert_eq!(SyscallError::PermissionDenied.to_errno(), 13);
        assert_eq!(SyscallError::NoSuchFile.to_errno(), 2);
        assert_eq!(SyscallError::InvalidArgument.to_errno(), 22);
        assert_eq!(SyscallError::OutOfMemory.to_errno(), 12);
        assert_eq!(SyscallError::Interrupted.to_errno(), 4);
        assert_eq!(SyscallError::TryAgain.to_errno(), 11);
        assert_eq!(SyscallError::NotSupported.to_errno(), 38);
    }

    // --- AAA Test 2: KernelAbi constants are correct ---
    #[test]
    fn test_kernel_abi_constants() {
        // Arrange
        let kernel = abi();

        // Act + Assert
        assert_eq!(kernel.arch, "x86_64");
        assert_eq!(kernel.abi_version, 5);
        assert_eq!(kernel.page_size, 4096);
    }

    // --- AAA Test 3: errno_to_str maps known values ---
    #[test]
    fn test_errno_to_str_known() {
        // Arrange / Act / Assert
        assert!(errno_to_str(2).contains("ENOENT"));
        assert!(errno_to_str(12).contains("ENOMEM"));
        assert!(errno_to_str(22).contains("EINVAL"));
        assert!(errno_to_str(13).contains("EACCES"));
    }

    // --- AAA Test 4: errno_to_str returns fallback for unknown ---
    #[test]
    fn test_errno_to_str_unknown() {
        // Arrange
        let unknown = 9999;

        // Act
        let description = errno_to_str(unknown);

        // Assert
        assert_eq!(description, "Unknown errno");
    }

    // --- AAA Test 5: Syscall enum numeric values are correct ---
    #[test]
    fn test_syscall_numbers() {
        // Arrange / Act / Assert
        assert_eq!(Syscall::Read as u64, 0);
        assert_eq!(Syscall::Write as u64, 1);
        assert_eq!(Syscall::Open as u64, 2);
        assert_eq!(Syscall::Exit as u64, 60);
        assert_eq!(Syscall::Getuid as u64, 102);
        assert_eq!(Syscall::Fork as u64, 57);
        assert_eq!(Syscall::Getpid as u64, 39);
    }
}
