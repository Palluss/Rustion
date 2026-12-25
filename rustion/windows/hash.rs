// SPDX-License-Identifier: GPL-3.0-only
use std::fmt::Write;
use std::io::{self, Error, Read};
use std::ptr::{null, null_mut};

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptCreateHash(
        alg: usize,
        hash: *mut usize,
        obj: *mut u8,
        size: u32,
        key: *const u8,
        len: u32,
        flags: u32,
    ) -> i32;
    fn BCryptHashData(hash: usize, bytes: *const u8, size: u32, flags: u32) -> i32;
    fn BCryptFinishHash(hash: usize, out: *mut u8, size: u32, flags: u32) -> i32;
    fn BCryptDestroyHash(hash: usize) -> i32;
}

fn check(status: i32) -> io::Result<()> {
    if status < 0 {
        return Err(Error::other(format!("BCrypt: {status:#x}")));
    }
    Ok(())
}

pub(super) fn sha256(reader: &mut impl Read, size: u64) -> io::Result<String> {
    const SHA256_HANDLE: usize = 0x41;
    let mut hash = 0;
    // SAFETY: Windows 10+ SHA256 pseudo-handle, OS-managed allocation, no key.
    check(unsafe { BCryptCreateHash(SHA256_HANDLE, &raw mut hash, null_mut(), 0, null(), 0, 0) })?;
    let result = digest(reader, size, hash);
    // SAFETY: sole owner, no further use even on I/O failure.
    check(unsafe { BCryptDestroyHash(hash) })?;
    result
}

fn digest(reader: &mut impl Read, size: u64, hash: usize) -> io::Result<String> {
    const BLOCK: usize = 16384;
    let mut buf = [0; BLOCK];
    for offset in (0..size).step_by(BLOCK) {
        let count = u32::try_from((size - offset).min(BLOCK as u64)).map_err(Error::other)?;
        reader.read_exact(&mut buf[..count as usize])?;
        // SAFETY: hash remains live and count fits the initialized buffer.
        check(unsafe { BCryptHashData(hash, buf.as_ptr(), count, 0) })?;
    }
    if reader.read(&mut buf[..1])? != 0 {
        return Err(Error::other("Arquivo maior que o esperado"));
    }
    let mut bytes = [0u8; 32];
    // SAFETY: SHA-256 produces exactly 32 bytes.
    check(unsafe { BCryptFinishHash(hash, bytes.as_mut_ptr(), 32, 0) })?;
    let mut hex = String::with_capacity(64);
    for byte in bytes {
        write!(hex, "{byte:02x}").map_err(Error::other)?;
    }
    Ok(hex)
}
