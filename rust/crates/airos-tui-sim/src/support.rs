//! `/support.cgi`'s file (`Device.support_file`): a folder and its text files in a tar, gzipped, as
//! Python's `tarfile.open(fileobj=buf, mode="w:gz")` writes them. The tar is written by hand (the
//! `tar` crate is not in the offline cache): Python's default format, PAX, writes these short ASCII
//! names and small numbers as plain ustar headers. The gzip stream is flate2's with the header
//! Python writes (no name, the time, level 6, the system unknown); Python 3.15 links zlib-ng, so
//! the compressed bytes differ while the tar inside is the same.

use std::io::Write as _;

use flate2::{Compression, GzBuilder};

use crate::clock;
use crate::pyint::int_of_float;

/// `tarfile.BLOCKSIZE` and `tarfile.RECORDSIZE`.
const BLOCK: usize = 512;
const RECORD: usize = BLOCK * 20;

/// `TarFile.gzopen`'s `compresslevel` in Python 3.15 (9 before it).
const LEVEL: u32 = 6;

/// `itn(n, digits)` of the ustar format: `n` in octal, `digits - 1` digits and a NUL. A number
/// past them would make Python write a pax header, which these members never need: `Err`.
fn itn(n: i64, digits: u32) -> Result<Vec<u8>, String> {
    let limit = 8_i64.pow(digits - 1);
    if !(0..limit).contains(&n) {
        return Err(format!("ValueError: {n} does not fit a ustar number field"));
    }
    let mut field = format!("{n:0width$o}", width = (digits - 1) as usize).into_bytes();
    field.push(0);
    Ok(field)
}

/// `stn(text, length)`: the text's bytes (ASCII here), cut or padded with NULs to `length`.
fn stn(text: &str, length: usize) -> Vec<u8> {
    let mut field: Vec<u8> = text.bytes().take(length).collect();
    field.resize(length, 0);
    field
}

/// `TarInfo.tobuf()`'s header block (`_create_header` with `POSIX_MAGIC`): a folder (type `5`,
/// mode 0755) or a regular file (type `0`, mode 0644), owner 0, no names of owner or group, no
/// device numbers; the checksum as `%06o`, a NUL and the space left of the blank field.
fn header(name: &str, folder: bool, size: usize, mtime: i64) -> Result<Vec<u8>, String> {
    let mode = if folder { 0o755 } else { 0o644 };
    let size = i64::try_from(size).map_err(|e| format!("OverflowError: {e}"))?;
    let mut block = stn(name, 100);
    block.extend(itn(mode, 8)?);
    block.extend(itn(0, 8)?); // uid
    block.extend(itn(0, 8)?); // gid
    block.extend(itn(size, 12)?);
    block.extend(itn(mtime, 12)?);
    block.extend(b"        "); // the checksum's field, blank while it is summed
    block.push(if folder { b'5' } else { b'0' });
    block.extend(stn("", 100)); // linkname
    block.extend(b"ustar\x0000");
    block.extend(stn("", 32)); // uname
    block.extend(stn("", 32)); // gname
    block.extend(stn("", 8)); // devmajor
    block.extend(stn("", 8)); // devminor
    block.extend(stn("", 155)); // prefix
    block.resize(BLOCK, 0);
    let sum: u32 = block.iter().map(|&b| u32::from(b)).sum();
    let checksum = format!("{sum:06o}\0");
    if checksum.len() != 7 {
        return Err(format!("ValueError: checksum {sum} too large"));
    }
    block[148..155].copy_from_slice(checksum.as_bytes());
    Ok(block)
}

/// NULs up to the next multiple of `size`.
fn pad(out: &mut Vec<u8>, size: usize) {
    let rest = out.len() % size;
    if rest > 0 {
        out.resize(out.len() + size - rest, 0);
    }
}

/// The tar of `folder/` and its `files`, each stamped `int(time.time())` as it is added; then
/// two zero blocks, and the whole padded to a record (`TarFile.close`).
pub fn tar(folder: &str, files: &[(&str, String)]) -> Result<Vec<u8>, String> {
    let mut out = header(&format!("{folder}/"), true, 0, int_of_float(clock::now())?)?;
    for (name, text) in files {
        let data = text.as_bytes();
        let mtime = int_of_float(clock::now())?;
        out.extend(header(
            &format!("{folder}/{name}"),
            false,
            data.len(),
            mtime,
        )?);
        out.extend(data);
        pad(&mut out, BLOCK);
    }
    out.extend([0; BLOCK * 2]);
    pad(&mut out, RECORD);
    Ok(out)
}

/// `tarfile.open(mode="w:gz")` of `folder/` and its `files`: the gzip header's time is read as
/// it opens, before the members'.
pub fn tar_gz(folder: &str, files: &[(&str, String)]) -> Result<Vec<u8>, String> {
    let mtime = int_of_float(clock::now())?;
    let mtime = u32::try_from(mtime)
        .map_err(|_| "struct.error: 'I' format requires 0 <= number <= 4294967295".to_owned())?;
    let data = tar(folder, files)?;
    let mut gzip = GzBuilder::new()
        .mtime(mtime)
        .operating_system(255)
        .write(Vec::new(), Compression::new(LEVEL));
    gzip.write_all(&data).map_err(|e| format!("OSError: {e}"))?;
    gzip.finish().map_err(|e| format!("OSError: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_header_as_tarfile_writes_it() {
        // Python 3.15: TarInfo("d/x"), size 5, mtime 1797294031, tobuf() (PAX format)
        let block = header("d/x", false, 5, 1_797_294_031).unwrap();
        assert_eq!(block.len(), BLOCK);
        assert_eq!(
            &block[100..157],
            b"0000644\x000000000\x000000000\x0000000000005\x0015310103717\x00006412\x00 0"
        );
        assert_eq!(&block[257..265], b"ustar\x0000");
        let folder = header("d/", true, 0, 1_797_294_031).unwrap();
        assert_eq!(&folder[148..157], b"006225\x00 5");
        assert!(itn(8_i64.pow(11), 12).is_err());
        assert!(itn(-1, 12).is_err());
    }
}
