//! A copy of the library that came from the owner's server (`ADR-0050`), in a
//! folder of the application's own: the card, the library file up to the end
//! of its contents, and the parts that have come, each a file of its own.
//!
//! What comes is taken here and nowhere else. The card must be signed by a key
//! the application trusts and not be past its date; the contents must be the
//! ones the card names, and a part the one the contents name. Only then is it
//! written, to a file beside first, so that a computer that dies on the way
//! leaves the copy it had. Whoever carries the bytes - the window, over the
//! network - decides nothing about them.
//!
//! A newer edition gathers beside the one in use and takes its place whole,
//! when everything it needs is here: what every car needs, and the parts of the
//! cars this computer has met. A card for the edition in use only replaces the
//! card, which is how a copy lives on past its first month.

use crate::issue::{self, BundleDigest};
use crate::pack::{PackFile, Piece, PieceKind, PACK_FILE_NAME, PARTS_FOLDER};
use crate::ISSUE_STAMP_FILE;
use app_contracts::{LibraryIssueIntegrity, LibraryPart};
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};

/// What the library file's contents are called before any part is known.
pub const CONTENTS: &str = "contents";
/// Where an edition on its way gathers.
const NEXT: &str = "next";

/// Why something was not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotTaken {
    /// Not a card, or not one signed by a key this application trusts.
    Card,
    /// The card's last day is past by this computer's clock.
    OutOfDate,
    /// Not the bytes that were asked for.
    Part,
    /// The computer would not write it.
    Disk,
}

impl NotTaken {
    /// The word the window knows it by.
    pub fn word(self) -> &'static str {
        match self {
            Self::Card => "CARD_NOT_OURS",
            Self::OutOfDate => "CARD_OUT_OF_DATE",
            Self::Part => "PART_NOT_THE_ONE",
            Self::Disk => "NOT_WRITTEN",
        }
    }
}

/// A piece as it is asked for.
pub(crate) fn part_of(piece: &Piece) -> LibraryPart {
    LibraryPart {
        name: piece.name.clone(),
        sha256: piece.sha256.clone(),
        length: piece.length,
    }
}

/// The folder such a copy is kept in.
pub struct ServerCopy {
    folder: PathBuf,
}

impl ServerCopy {
    pub fn at(folder: &Path) -> Self {
        Self {
            folder: folder.to_path_buf(),
        }
    }

    /// Take a card, and say what has to be brought for it: nothing where the
    /// copy in use is the one it names. `today` is `YYYY-MM-DD`.
    pub fn take_card(
        &self,
        text: &str,
        trusted_keys: &[&str],
        today: &str,
    ) -> Result<Vec<LibraryPart>, NotTaken> {
        let card: Value = serde_json::from_str(text).map_err(|_| NotTaken::Card)?;
        let named = named_contents(&card).ok_or(NotTaken::Card)?;
        let library = [BundleDigest {
            name: PACK_FILE_NAME.to_string(),
            sha256: named.clone(),
            embedded_code: None,
        }];
        match issue::verify_digests(Some(&card), &library, trusted_keys, today)
            .map(|verdict| verdict.integrity)
        {
            Some(LibraryIssueIntegrity::Matches) => {}
            Some(LibraryIssueIntegrity::Expired) => return Err(NotTaken::OutOfDate),
            _ => return Err(NotTaken::Card),
        }
        if head(&self.folder).is_some_and(|held| held.contents_sha256 == named) {
            let _ = std::fs::remove_dir_all(self.next());
            put(&self.folder.join(ISSUE_STAMP_FILE), text.as_bytes())?;
        } else {
            if head(&self.next()).is_some_and(|held| held.contents_sha256 != named) {
                let _ = std::fs::remove_file(self.next().join(PACK_FILE_NAME));
            }
            put(&self.next().join(ISSUE_STAMP_FILE), text.as_bytes())?;
        }
        Ok(self.awaited())
    }

    /// Take what was brought, and say what is still to be. The bytes say what
    /// they are: the contents the card on its way names, or a part that these
    /// contents or those in use name; anything else is not taken.
    pub fn take_part(&self, bytes: &[u8]) -> Result<Vec<LibraryPart>, NotTaken> {
        if let Ok(came) = PackFile::from_bytes(bytes.to_vec()) {
            if self.on_its_way().as_ref() != Some(&came.contents_sha256)
                || came.head_length() != bytes.len() as u64
            {
                return Err(NotTaken::Part);
            }
            put(&self.next().join(PACK_FILE_NAME), bytes)?;
            return Ok(self.awaited());
        }
        let piece = [head(&self.next()), head(&self.folder)]
            .iter()
            .flatten()
            .flat_map(|held| &held.contents.pieces)
            .find(|piece| PackFile::is_piece(piece, bytes))
            .cloned()
            .ok_or(NotTaken::Part)?;
        put(&self.parts().join(&piece.sha256), bytes)?;
        Ok(self.awaited())
    }

    /// The copy as it is to be opened: a newer edition that has come whole
    /// takes the place of the one in use, whose parts it does not name go.
    pub fn settle(&self) {
        let Some(next) = head(&self.next()) else {
            return;
        };
        if !self.awaited().is_empty() {
            return;
        }
        // The file first: under the old card it is refused, and a card for it
        // is all that is asked for then.
        for name in [PACK_FILE_NAME, ISSUE_STAMP_FILE] {
            if std::fs::rename(self.next().join(name), self.folder.join(name)).is_err() {
                return;
            }
        }
        let _ = std::fs::remove_dir_all(self.next());
        for entry in std::fs::read_dir(self.parts())
            .into_iter()
            .flatten()
            .flatten()
        {
            let named = entry.file_name().to_str().is_some_and(|name| {
                next.contents
                    .pieces
                    .iter()
                    .any(|piece| piece.sha256 == name)
            });
            if !named {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    /// What is still to be brought before the copy can be opened: of the
    /// edition on its way if there is one, of the one in use otherwise.
    fn awaited(&self) -> Vec<LibraryPart> {
        let in_use = head(&self.folder);
        let on_its_way = self.on_its_way();
        let gathering = match &on_its_way {
            None => in_use.clone(),
            Some(named) => match head(&self.next()) {
                Some(held) => Some(held),
                None => {
                    return vec![LibraryPart {
                        name: CONTENTS.to_string(),
                        sha256: named.clone(),
                        length: 0,
                    }]
                }
            },
        };
        let Some(gathering) = gathering else {
            return Vec::new();
        };
        let met = |piece: &Piece| {
            on_its_way.is_some()
                && in_use
                    .as_ref()
                    .and_then(|held| held.piece(&piece.name))
                    .is_some_and(|held| self.has(held))
        };
        gathering
            .contents
            .pieces
            .iter()
            .filter(|piece| match piece.kind {
                PieceKind::Overview | PieceKind::Global | PieceKind::Common => true,
                PieceKind::Programme => met(piece),
                PieceKind::Help => false,
            })
            .filter(|piece| !self.has(piece))
            .map(part_of)
            .collect()
    }

    /// The contents the card on its way names, where one is.
    fn on_its_way(&self) -> Option<String> {
        let card = std::fs::read_to_string(self.next().join(ISSUE_STAMP_FILE)).ok()?;
        named_contents(&serde_json::from_str(&card).ok()?)
    }

    fn has(&self, piece: &Piece) -> bool {
        std::fs::read(self.parts().join(&piece.sha256))
            .is_ok_and(|bytes| PackFile::is_piece(piece, &bytes))
    }

    fn next(&self) -> PathBuf {
        self.folder.join(NEXT)
    }

    fn parts(&self) -> PathBuf {
        self.folder.join(PARTS_FOLDER)
    }
}

/// The library file in `folder`, as far as its contents.
fn head(folder: &Path) -> Option<PackFile> {
    PackFile::open(&folder.join(PACK_FILE_NAME)).ok()
}

/// The SHA-256 a card names the library file's contents by.
fn named_contents(card: &Value) -> Option<String> {
    Some(
        card.get("bundles")?
            .get(PACK_FILE_NAME)?
            .as_str()?
            .to_ascii_lowercase(),
    )
}

/// Written beside and put in place whole: what stands under a name is all of
/// it, or what stood there before.
fn put(path: &Path, bytes: &[u8]) -> Result<(), NotTaken> {
    let write = || -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let beside = path.with_extension("coming");
        let mut file = std::fs::File::create(&beside)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        std::fs::rename(&beside, path)
    };
    write().map_err(|_| NotTaken::Disk)
}
