//! A library as it is sent: one archive with the library's file and its card
//! (`ADR-0048`, amended 2026-12-20). It is opened as it came. The owner had his
//! own copy on the desktop, packed, and the window that chose a folder did not
//! show it; every tester is sent the same.
//!
//! Nothing is unpacked to the disk: a copy of the library stays where the
//! person put it and there is no second one (`ADR-0019`). A packed file cannot
//! be read from the middle, as the library's file is read by the piece, so it
//! is unpacked into memory once - some 38 MB for the whole of what is issued.
//!
//! What is read of the ZIP format is what any packer writes for two files:
//! the list at its end, stored or deflated entries, sizes below 4 GB. An
//! archive under a password, split over several files, or of the 64-bit kind
//! is refused.

use crate::pack::{PACK_EXTENSION, PACK_FILE_NAME};
use crate::ISSUE_STAMP_FILE;
use flate2::{read::DeflateDecoder, Crc};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

// What is said when no library can be read from what was chosen. The window
// has each of these in its three languages, by the sentence itself; a test of
// the application core (`session_service`) holds the two to each other.

/// At the path chosen, or remembered from last time, there is nothing.
pub const NOTHING_THERE: &str =
    "There is no library here: it may have been moved or deleted. Choose it again.";
/// A folder with neither a library's file nor a card.
pub const NO_LIBRARY_IN_FOLDER: &str = "There is no ProwlOne library in this folder.";
/// A whole archive with other files in it.
pub const NO_LIBRARY_IN_ARCHIVE: &str = "There is no ProwlOne library in this archive.";
/// A copy as they were issued before 9 December 2026, a card and several
/// bundles: a person may keep several archives under much the same name.
pub const OLDER_LIBRARY: &str =
    "This archive holds an older copy of the library. Choose the newest one, or ask for it.";
/// An archive with two of them side by side: nobody can say which was meant.
pub const TWO_LIBRARIES: &str = "There is more than one library in this archive.";
/// An archive that cannot be opened without a password.
pub const UNDER_A_PASSWORD: &str = "This archive is under a password. Ask for one without it.";
/// An archive that cannot be read to its end.
pub const DAMAGED_ARCHIVE: &str =
    "This archive is damaged or was not downloaded to the end. Download it again.";
/// A file that is neither an archive nor a library's file.
pub const NOT_A_LIBRARY: &str = "This file is not a ProwlOne library, nor an archive with one.";

/// A library's file larger than this is not one that was issued: the whole of
/// it, every car in three languages, is 38 MB.
const MAX_LIBRARY_BYTES: u64 = 1 << 30;
/// A card is some five hundred bytes.
const MAX_CARD_BYTES: u64 = 1 << 20;
/// Room taken before anything is unpacked, whatever length the archive gives.
const ROOM_AT_ONCE: u64 = 64 << 20;

const END: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
const LISTED: [u8; 4] = [0x50, 0x4b, 0x01, 0x02];
const LOCAL: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];
/// The record at the end, without the remark that may follow it.
const END_BYTES: usize = 22;
const LISTED_BYTES: usize = 46;
const LOCAL_BYTES: usize = 30;

/// What an archive held.
pub struct Sent {
    /// The library's file by its own name, as the card names it.
    pub name: String,
    pub library: Vec<u8>,
    /// The card that lies beside it, if one does.
    pub card: Option<String>,
}

/// One file as the list at the archive's end has it.
struct Entry {
    name: String,
    flags: u16,
    method: u16,
    crc: u32,
    packed: u64,
    size: u64,
    at: u64,
}

impl Entry {
    fn file_name(&self) -> &str {
        self.name.rsplit('/').next().unwrap_or(&self.name)
    }

    /// The folder it lies in, with its closing slash; empty at the root.
    fn folder(&self) -> &str {
        &self.name[..self.name.len() - self.file_name().len()]
    }

    /// What a Mac leaves in an archive beside each file of its own.
    fn is_a_macs_shadow(&self) -> bool {
        self.name.starts_with("__MACOSX/") || self.file_name().starts_with("._")
    }

    fn is_a_library(&self) -> bool {
        !self.is_a_macs_shadow()
            && Path::new(self.file_name())
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case(PACK_EXTENSION))
    }
}

/// The library and its card out of the archive at `path`. The error is a
/// sentence for the person who chose the file.
pub fn read(path: &Path) -> Result<Sent, String> {
    let mut file =
        File::open(path).map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    let entries = match list(&mut file) {
        Ok(Some(entries)) => entries,
        Ok(None) => return Err(NOT_A_LIBRARY.to_string()),
        Err(_) => return Err(DAMAGED_ARCHIVE.to_string()),
    };
    let mut libraries: Vec<&Entry> = entries
        .iter()
        .filter(|entry| entry.is_a_library())
        .collect();
    // The one nearest the top: a person may have packed the folder itself.
    libraries.sort_by_key(|entry| entry.name.matches('/').count());
    let has_a_card = || {
        entries
            .iter()
            .any(|one| one.file_name() == ISSUE_STAMP_FILE)
    };
    let library = match libraries.as_slice() {
        [] if has_a_card() => return Err(OLDER_LIBRARY.to_string()),
        [] => return Err(NO_LIBRARY_IN_ARCHIVE.to_string()),
        [only] => *only,
        [first, second, ..] => {
            if first.name.matches('/').count() == second.name.matches('/').count() {
                return Err(TWO_LIBRARIES.to_string());
            }
            *first
        }
    };
    let card = entries
        .iter()
        .find(|entry| entry.file_name() == ISSUE_STAMP_FILE && entry.folder() == library.folder());
    let name = match library.file_name() {
        "" => PACK_FILE_NAME.to_string(),
        name => name.to_string(),
    };
    Ok(Sent {
        name,
        library: unpack(&mut file, library, MAX_LIBRARY_BYTES)?,
        card: match card {
            Some(card) => {
                let bytes = unpack(&mut file, card, MAX_CARD_BYTES)?;
                Some(String::from_utf8(bytes).map_err(|_| DAMAGED_ARCHIVE.to_string())?)
            }
            None => None,
        },
    })
}

/// The files the archive names at its end; `None` where this is no archive.
fn list(file: &mut File) -> io::Result<Option<Vec<Entry>>> {
    let length = file.seek(SeekFrom::End(0))?;
    // The end record is the last thing but for a remark of up to 64 KB.
    let tail = length.min((END_BYTES + usize::from(u16::MAX)) as u64);
    file.seek(SeekFrom::Start(length - tail))?;
    let mut end = vec![0u8; tail as usize];
    file.read_exact(&mut end)?;
    let Some(at) = end
        .windows(END.len())
        .enumerate()
        .rev()
        .find(|(at, window)| **window == END && at + END_BYTES <= end.len())
        .map(|(at, _)| at)
    else {
        let mut first = [0u8; 4];
        file.seek(SeekFrom::Start(0))?;
        // An archive whose end is gone is a damaged one, and not another file.
        return match file.read_exact(&mut first) {
            Ok(()) if first == LOCAL => Err(broken()),
            _ => Ok(None),
        };
    };
    let end = &end[at..];
    let count = u64::from(two(end, 10));
    let size = u64::from(four(end, 12));
    let start = u64::from(four(end, 16));
    // Split over several files, or of the 64-bit kind, whose numbers here are
    // all ones: neither is how a library is sent.
    if two(end, 4) != 0 || count == u64::from(u16::MAX) || start == u64::from(u32::MAX) {
        return Err(broken());
    }
    if start + size > length {
        return Err(broken());
    }
    file.seek(SeekFrom::Start(start))?;
    let mut listed = vec![0u8; usize::try_from(size).map_err(|_| broken())?];
    file.read_exact(&mut listed)?;

    let mut entries = Vec::new();
    let mut rest = listed.as_slice();
    for _ in 0..count {
        if rest.len() < LISTED_BYTES || rest[..4] != LISTED {
            return Err(broken());
        }
        let name = usize::from(two(rest, 28));
        let whole = LISTED_BYTES + name + usize::from(two(rest, 30)) + usize::from(two(rest, 32));
        if rest.len() < whole {
            return Err(broken());
        }
        entries.push(Entry {
            name: String::from_utf8_lossy(&rest[LISTED_BYTES..LISTED_BYTES + name])
                .replace('\\', "/"),
            flags: two(rest, 8),
            method: two(rest, 10),
            crc: four(rest, 16),
            packed: u64::from(four(rest, 20)),
            size: u64::from(four(rest, 24)),
            at: u64::from(four(rest, 42)),
        });
        rest = &rest[whole..];
    }
    Ok(Some(entries))
}

/// One file's bytes, unpacked, and checked against the length and the check
/// sum the archive gives for it.
fn unpack(file: &mut File, entry: &Entry, most: u64) -> Result<Vec<u8>, String> {
    if entry.flags & 1 != 0 {
        return Err(UNDER_A_PASSWORD.to_string());
    }
    if entry.size > most {
        return Err(NO_LIBRARY_IN_ARCHIVE.to_string());
    }
    let bytes = read_entry(file, entry).map_err(|_| DAMAGED_ARCHIVE.to_string())?;
    let mut sum = Crc::new();
    sum.update(&bytes);
    if bytes.len() as u64 != entry.size || sum.sum() != entry.crc {
        return Err(DAMAGED_ARCHIVE.to_string());
    }
    Ok(bytes)
}

fn read_entry(file: &mut File, entry: &Entry) -> io::Result<Vec<u8>> {
    let mut local = [0u8; LOCAL_BYTES];
    file.seek(SeekFrom::Start(entry.at))?;
    file.read_exact(&mut local)?;
    if local[..4] != LOCAL {
        return Err(broken());
    }
    let names = u64::from(two(&local, 26)) + u64::from(two(&local, 28));
    file.seek(SeekFrom::Start(entry.at + LOCAL_BYTES as u64 + names))?;
    let packed = file.take(entry.packed);
    let mut bytes = Vec::with_capacity(entry.size.min(ROOM_AT_ONCE) as usize);
    // One byte past what is promised is enough to know that it is not kept.
    match entry.method {
        0 => packed.take(entry.size + 1).read_to_end(&mut bytes)?,
        8 => DeflateDecoder::new(packed)
            .take(entry.size + 1)
            .read_to_end(&mut bytes)?,
        _ => return Err(broken()),
    };
    Ok(bytes)
}

fn two(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn four(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn broken() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "not a whole archive")
}
