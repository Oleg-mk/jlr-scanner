//! The library as one file (`ROADMAP.md`, item 6; the owner agreed the design
//! on 2026-12-09, with the sizes measured on his copy): a table of contents,
//! then pieces each packed on its own. A piece is a bundle as the exporter
//! writes one - a gzip of a JSON array of manifests - so it is read by the
//! same streaming reader as a bundle. The contents name each piece's place in
//! the file, what it covers and the SHA-256 of its packed bytes; the card
//! (`issued_to.json`, `ADR-0019`) lists the file under the SHA-256 of its
//! contents, as it lists a bundle under the SHA-256 of its text, so one
//! signature covers every piece.
//!
//! The pieces:
//!
//! - `global`: the VIN tables, needed before the car is known;
//! - `common`: what is tied to no programme;
//! - `programme/<P>`: what is tied to programme `P` (a record naming two
//!   programmes is in both);
//! - `help/<MODULE>/<language>`: SDD's fault-code help for one module family
//!   in one language (`_ANY` for help tied to no single module) - the bulk of
//!   the library, 502 of its 846 MB.
//!
//! The server hands out the same pieces as files (`ADR-0047`, ProwlOne
//! Cloud). File layout: the eight bytes `PROWLONE`, the format version and
//! the contents' length (little-endian `u32`, `u64`), the contents (JSON),
//! then the pieces, at offsets counted from the end of the contents.

use crate::manifest_stream;
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use knowledge::{manifest_file, DimensionConstraint, IngestionBatch, KnowledgeRecord};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// The first bytes of a library file.
pub const PACK_MAGIC: &[u8; 8] = b"PROWLONE";
/// The layout this application writes and reads.
pub const PACK_VERSION: u32 = 1;
/// What the contents say they are.
pub const PACK_FORMAT: &str = "prowlone-library";
/// A library file's extension; a folder holding one is loaded from it.
pub const PACK_EXTENSION: &str = "prowlone";
/// The name the packing tool gives the file.
pub const PACK_FILE_NAME: &str = "library.prowlone";
/// The magic, the version and the contents' length.
const HEADER_BYTES: u64 = 20;
/// Contents larger than this are not a library's (about 600 pieces take 150 KB).
const MAX_CONTENTS_BYTES: u64 = 64 << 20;
/// Sources of SDD's Russian packs are named `<stem>-rus` by the exporter.
const RUSSIAN_SOURCE_SUFFIX: &str = "-rus";
/// The help piece of help tied to no single module.
pub const ANY_MODULE: &str = "_ANY";

/// What a piece covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PieceKind {
    Global,
    Common,
    Programme,
    Help,
}

/// One piece as the contents name it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    pub name: String,
    pub kind: PieceKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// From the end of the contents.
    pub offset: u64,
    pub length: u64,
    /// SHA-256 of the piece's packed bytes, lowercase hex.
    pub sha256: String,
    pub manifests: u64,
    pub records: u64,
}

/// The table of contents.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contents {
    pub format: String,
    pub version: u32,
    pub pieces: Vec<Piece>,
}

/// A library file opened: its contents read and hashed, its pieces read on
/// request.
#[derive(Clone, Debug)]
pub struct PackFile {
    path: PathBuf,
    pub contents: Contents,
    /// SHA-256 of the contents' bytes, lowercase hex: what the card names the
    /// file by.
    pub contents_sha256: String,
    pieces_start: u64,
}

impl PackFile {
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut file = BufReader::new(File::open(path)?);
        let mut header = [0u8; HEADER_BYTES as usize];
        file.read_exact(&mut header)?;
        if &header[..8] != PACK_MAGIC {
            return Err(invalid("not a ProwlOne library file".to_string()));
        }
        let version = u32::from_le_bytes(header[8..12].try_into().expect("four bytes"));
        if version != PACK_VERSION {
            return Err(invalid(format!(
                "a library file of format {version}; this application reads format {PACK_VERSION}"
            )));
        }
        let length = u64::from_le_bytes(header[12..20].try_into().expect("eight bytes"));
        if length > MAX_CONTENTS_BYTES {
            return Err(invalid(
                "the library file's contents are too large to be a library's".to_string(),
            ));
        }
        let mut text = vec![0u8; length as usize];
        file.read_exact(&mut text)?;
        let contents: Contents = serde_json::from_slice(&text).map_err(|error| {
            invalid(format!(
                "the library file's contents cannot be read: {error}"
            ))
        })?;
        if contents.format != PACK_FORMAT || contents.version != PACK_VERSION {
            return Err(invalid(
                "the library file's contents are not a ProwlOne library's".to_string(),
            ));
        }
        Ok(Self {
            path: path.to_path_buf(),
            contents,
            contents_sha256: hex(&Sha256::digest(&text)),
            pieces_start: HEADER_BYTES + length,
        })
    }

    /// The file's path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// One piece's manifests, each handed over as its own text. The packed
    /// bytes are read whole and checked against the contents first: a piece
    /// that is not the one the contents name is an error, and nothing of it is
    /// handed over.
    pub fn for_each_manifest(
        &self,
        piece: &Piece,
        each: impl FnMut(usize, &str),
    ) -> Result<usize, String> {
        let bytes = self.piece_bytes(piece)?;
        manifest_stream::for_each_manifest(GzDecoder::new(&bytes[..]), each)
            .map(|(count, _)| count)
            .map_err(|error| format!("piece {}: {error}", piece.name))
    }

    /// One piece's packed bytes, as the server hands it out, checked against
    /// the contents.
    pub fn piece_bytes(&self, piece: &Piece) -> Result<Vec<u8>, String> {
        let length = usize::try_from(piece.length)
            .map_err(|_| format!("piece {} is too large for this computer", piece.name))?;
        let mut file = File::open(&self.path).map_err(|error| error.to_string())?;
        file.seek(SeekFrom::Start(self.pieces_start + piece.offset))
            .map_err(|error| format!("piece {}: {error}", piece.name))?;
        let mut bytes = vec![0u8; length];
        file.read_exact(&mut bytes)
            .map_err(|error| format!("piece {}: {error}", piece.name))?;
        if hex(&Sha256::digest(&bytes)) != piece.sha256 {
            return Err(format!(
                "piece {} is not the one the library's contents name",
                piece.name
            ));
        }
        Ok(bytes)
    }
}

/// What a packing wrote.
#[derive(Clone, Debug)]
pub struct PackReport {
    pub pieces: Vec<Piece>,
    pub contents_sha256: String,
    pub bundles: usize,
    pub manifests_in: usize,
    pub records_in: usize,
    pub bytes: u64,
}

/// Pack an exported library folder - its bundles, packed or not - into one
/// file. Every record lands in each piece it belongs to; the evidence a
/// piece's records cite goes with them, and evidence that no record cites
/// goes to `common` with its source, so that nothing of the folder is lost.
/// An issue stamp in the folder is not carried: a library file is issued by
/// a card of its own.
pub fn write_pack(library: &Path, out: &Path) -> Result<PackReport, String> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(library)
        .map_err(|error| format!("cannot read {}: {error}", library.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    manifest_file::is_manifest(name) && name != crate::ISSUE_STAMP_FILE
                })
        })
        .collect();
    files.sort();
    if files.is_empty() {
        return Err(format!("no manifests in {}", library.display()));
    }

    let mut writers: BTreeMap<PieceKey, PieceWriter> = BTreeMap::new();
    let (mut manifests_in, mut records_in) = (0usize, 0usize);
    for path in &files {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("manifest")
            .to_string();
        let stem = bundle_stem(&name);
        let mut failure: Option<String> = None;
        let reader = manifest_file::open(path).map_err(|error| format!("{name}: {error}"))?;
        manifest_stream::for_each_manifest(reader, |index, text| {
            if failure.is_some() {
                return;
            }
            let batch: IngestionBatch = match serde_json::from_str(text) {
                Ok(batch) => batch,
                Err(error) => {
                    failure = Some(format!("{name}#{index}: {error}"));
                    return;
                }
            };
            manifests_in += 1;
            records_in += batch.records.len();
            for (key, part) in split(&stem, batch) {
                if let Err(error) = writers
                    .entry(key)
                    .or_insert_with(PieceWriter::new)
                    .push(&part)
                {
                    failure = Some(format!("{name}#{index}: {error}"));
                    return;
                }
            }
        })
        .map_err(|error| format!("{name}: {error}"))?;
        if let Some(failure) = failure {
            return Err(failure);
        }
    }

    let mut pieces = Vec::with_capacity(writers.len());
    let mut blobs = Vec::with_capacity(writers.len());
    let mut offset = 0u64;
    for (key, writer) in writers {
        let (bytes, manifests, records) = writer.finish().map_err(|error| error.to_string())?;
        pieces.push(Piece {
            name: key.name(),
            kind: key.kind,
            programme: (key.kind == PieceKind::Programme).then(|| key.scope.clone()),
            module: (key.kind == PieceKind::Help).then(|| key.scope.clone()),
            language: key.language.clone(),
            offset,
            length: bytes.len() as u64,
            sha256: hex(&Sha256::digest(&bytes)),
            manifests,
            records,
        });
        offset += bytes.len() as u64;
        blobs.push(bytes);
    }
    let contents = Contents {
        format: PACK_FORMAT.to_string(),
        version: PACK_VERSION,
        pieces,
    };
    let text = serde_json::to_vec(&contents).map_err(|error| error.to_string())?;
    let write = || -> io::Result<u64> {
        let mut file = BufWriter::new(File::create(out)?);
        file.write_all(PACK_MAGIC)?;
        file.write_all(&PACK_VERSION.to_le_bytes())?;
        file.write_all(&(text.len() as u64).to_le_bytes())?;
        file.write_all(&text)?;
        for blob in &blobs {
            file.write_all(blob)?;
        }
        file.flush()?;
        Ok(HEADER_BYTES + text.len() as u64 + offset)
    };
    let bytes = write().map_err(|error| format!("cannot write {}: {error}", out.display()))?;
    Ok(PackReport {
        pieces: contents.pieces,
        contents_sha256: hex(&Sha256::digest(&text)),
        bundles: files.len(),
        manifests_in,
        records_in,
        bytes,
    })
}

/// Which piece something belongs in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct PieceKey {
    kind: PieceKind,
    scope: String,
    language: Option<String>,
}

impl PieceKey {
    fn global() -> Self {
        Self {
            kind: PieceKind::Global,
            scope: String::new(),
            language: None,
        }
    }

    fn common() -> Self {
        Self {
            kind: PieceKind::Common,
            scope: String::new(),
            language: None,
        }
    }

    fn programme(programme: &str) -> Self {
        Self {
            kind: PieceKind::Programme,
            scope: programme.to_ascii_uppercase(),
            language: None,
        }
    }

    fn help(module: &str, language: &str) -> Self {
        Self {
            kind: PieceKind::Help,
            scope: module.to_ascii_uppercase(),
            language: Some(language.to_string()),
        }
    }

    fn name(&self) -> String {
        match self.kind {
            PieceKind::Global => "global".to_string(),
            PieceKind::Common => "common".to_string(),
            PieceKind::Programme => format!("programme/{}", self.scope),
            PieceKind::Help => format!(
                "help/{}/{}",
                self.scope,
                self.language.as_deref().unwrap_or("en")
            ),
        }
    }
}

/// `dtc_help.json.gz` → `dtc_help`.
fn bundle_stem(name: &str) -> String {
    name.trim_end_matches(".gz")
        .trim_end_matches(".json")
        .to_string()
}

/// The pieces one record belongs in.
fn keys_of(stem: &str, language: &str, record: &KnowledgeRecord) -> Vec<PieceKey> {
    if stem == "vin_decode" {
        return vec![PieceKey::global()];
    }
    if stem == "dtc_help" {
        return match &record.applicability.ecu_family {
            DimensionConstraint::OneOf { values } if !values.is_empty() => values
                .iter()
                .map(|module| PieceKey::help(module, language))
                .collect(),
            _ => vec![PieceKey::help(ANY_MODULE, language)],
        };
    }
    match &record.applicability.vehicle_program {
        DimensionConstraint::OneOf { values } if !values.is_empty() => values
            .iter()
            .map(|programme| PieceKey::programme(programme))
            .collect(),
        _ => vec![PieceKey::common()],
    }
}

/// One manifest split into the pieces its records belong in, each part with
/// the manifest's source and the evidence its records cite.
fn split(stem: &str, batch: IngestionBatch) -> Vec<(PieceKey, IngestionBatch)> {
    let language = if batch.source.id.0.ends_with(RUSSIAN_SOURCE_SUFFIX) {
        "ru"
    } else {
        "en"
    };
    let mut groups: BTreeMap<PieceKey, Vec<KnowledgeRecord>> = BTreeMap::new();
    for record in &batch.records {
        for key in keys_of(stem, language, record) {
            groups.entry(key).or_default().push(record.clone());
        }
    }
    let cited_anywhere: BTreeSet<&str> = batch
        .records
        .iter()
        .flat_map(|record| record.evidence_ids.iter().map(|id| id.0.as_str()))
        .collect();
    let uncited: Vec<_> = batch
        .evidence
        .iter()
        .filter(|evidence| !cited_anywhere.contains(evidence.id.0.as_str()))
        .cloned()
        .collect();
    let mut parts: Vec<(PieceKey, IngestionBatch)> = groups
        .into_iter()
        .map(|(key, records)| {
            let cited: BTreeSet<&str> = records
                .iter()
                .flat_map(|record| record.evidence_ids.iter().map(|id| id.0.as_str()))
                .collect();
            let evidence = batch
                .evidence
                .iter()
                .filter(|evidence| cited.contains(evidence.id.0.as_str()))
                .cloned()
                .collect();
            (
                key,
                IngestionBatch {
                    schema_version: batch.schema_version,
                    source: batch.source.clone(),
                    evidence,
                    records,
                },
            )
        })
        .collect();
    // A manifest with no records, or evidence no record cites: kept, in
    // `common`, so that the file holds everything the folder held.
    if batch.records.is_empty() || !uncited.is_empty() {
        parts.push((
            PieceKey::common(),
            IngestionBatch {
                schema_version: batch.schema_version,
                source: batch.source.clone(),
                evidence: uncited,
                records: Vec::new(),
            },
        ));
    }
    parts
}

/// A piece written packed, in memory, as its manifests come.
struct PieceWriter {
    encoder: GzEncoder<Vec<u8>>,
    manifests: u64,
    records: u64,
}

impl PieceWriter {
    fn new() -> Self {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(b"[").expect("writing to memory");
        Self {
            encoder,
            manifests: 0,
            records: 0,
        }
    }

    fn push(&mut self, batch: &IngestionBatch) -> Result<(), String> {
        if self.manifests > 0 {
            self.encoder
                .write_all(b",\n")
                .map_err(|error| error.to_string())?;
        }
        serde_json::to_writer(&mut self.encoder, batch).map_err(|error| error.to_string())?;
        self.manifests += 1;
        self.records += batch.records.len() as u64;
        Ok(())
    }

    fn finish(mut self) -> io::Result<(Vec<u8>, u64, u64)> {
        self.encoder.write_all(b"]\n")?;
        Ok((self.encoder.finish()?, self.manifests, self.records))
    }
}

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
