//! Pack an exported library folder into one file (`ROADMAP.md`, item 6): a
//! table of contents and the pieces - global, common, one per programme, the
//! fault-code help per module and language - then read every piece back and
//! check it against the contents. The file is unissued: issue it with
//! `stamp_library` like a folder, and the card names it by its contents.
//!
//! Usage: `pack_library <library dir> <output file>`

use diagnostic_session::pack::{write_pack, PackFile, PieceKind};
use std::collections::BTreeMap;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(library), Some(out)) = (args.first(), args.get(1)) else {
        eprintln!("usage: pack_library <library dir> <output file>");
        std::process::exit(2);
    };
    let started = std::time::Instant::now();
    let report = write_pack(Path::new(library), Path::new(out))?;
    println!(
        "{} bundles, {} manifests, {} records -> {} pieces, {:.1} MB, contents {} ({:.1}s)",
        report.bundles,
        report.manifests_in,
        report.records_in,
        report.pieces.len(),
        report.bytes as f64 / 1e6,
        &report.contents_sha256[..16],
        started.elapsed().as_secs_f32()
    );
    let mut by_kind: BTreeMap<String, (usize, u64, u64)> = BTreeMap::new();
    for piece in &report.pieces {
        let kind = match piece.kind {
            PieceKind::Overview => "overview".to_string(),
            PieceKind::Global => "global".to_string(),
            PieceKind::Common => "common".to_string(),
            PieceKind::Programme => "programme".to_string(),
            PieceKind::Help => format!("help ({})", piece.language.as_deref().unwrap_or("?")),
        };
        let slot = by_kind.entry(kind).or_default();
        slot.0 += 1;
        slot.1 += piece.length;
        slot.2 += piece.records;
    }
    for (kind, (count, bytes, records)) in &by_kind {
        println!(
            "  {kind:14} {count:4} pieces {:8.2} MB {records:8} records",
            *bytes as f64 / 1e6
        );
    }

    // Read it back as the application will: every piece against the contents.
    let checked = std::time::Instant::now();
    let pack = PackFile::open(Path::new(out))?;
    let mut manifests = 0usize;
    for piece in &pack.contents.pieces {
        manifests += pack.for_each_manifest(piece, |_, _| {})?;
    }
    println!(
        "read back: {} pieces, {manifests} manifests, every piece matches the contents ({:.1}s)",
        pack.contents.pieces.len(),
        checked.elapsed().as_secs_f32()
    );
    Ok(())
}
