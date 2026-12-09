//! The library as one file (ROADMAP item 6): what a folder holds lands in the
//! file's pieces - global, common, one per programme, the help per module and
//! language - and loads from the file as it loaded from the folder; a piece
//! changed after packing leaves nothing of the file loaded; the card names
//! the file by the SHA-256 of its contents. Synthetic data only.

use app_contracts::{LibraryIssueIntegrity, LibraryState};
use diagnostic_session::issue::{
    key_id, public_key_hex, sign, signing_key_from_hex, IssueFields, ISSUER_NAME,
};
use diagnostic_session::pack::{write_pack, PackFile, PieceKind, PACK_FILE_NAME};
use diagnostic_session::{KnowledgeLibrary, ISSUE_STAMP_FILE};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

const MANIFEST: &str = include_str!("../../../fixtures/knowledge/synthetic/f5_architecture.json");
const TODAY: &str = "2026-09-06";
/// A test key; the application trusts only the owner's, never this one.
const TEST_SEED: &str = "0102030405060708091011121314151617181920212223242526272829303132";

fn temp(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("prowlone-pack-{tag}-{nanos}"));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

/// The synthetic manifest under ids of its own, tied to the programmes and
/// module given (`None`: to any), its source named as a Russian pack's when
/// asked.
fn variant(tag: &str, programmes: Option<&[&str]>, module: Option<&str>, russian: bool) -> Value {
    let mut manifest: Value = serde_json::from_str(MANIFEST).expect("fixture parses");
    let tag = if russian {
        format!("{tag}-rus")
    } else {
        tag.to_string()
    };
    let source_id = format!("{}-{tag}", manifest["source"]["id"].as_str().unwrap());
    let evidence_id = format!("{}.{tag}", manifest["evidence"][0]["id"].as_str().unwrap());
    let record_id = format!("{}-{tag}", manifest["records"][0]["id"].as_str().unwrap());
    manifest["source"]["id"] = json!(source_id);
    manifest["evidence"][0]["id"] = json!(evidence_id);
    manifest["evidence"][0]["source_id"] = json!(source_id);
    let record = &mut manifest["records"][0];
    record["id"] = json!(record_id);
    record["evidence_ids"] = json!([evidence_id]);
    record["applicability"]["vehicle_program"] = match programmes {
        Some(values) => json!({"state": "one_of", "values": values}),
        None => json!({"state": "any"}),
    };
    if let Some(module) = module {
        record["applicability"]["ecu_family"] = json!({"state": "one_of", "values": [module]});
    }
    manifest
}

/// A folder as the exporter writes one: a programme's bundle, one tied to no
/// programme, the help in two languages, the VIN tables.
fn folder() -> PathBuf {
    let dir = temp("folder");
    let bundles = [
        (
            "platform.json",
            vec![variant(
                "programmes",
                Some(&["PROGRAM-A", "PROGRAM-B"]),
                None,
                false,
            )],
        ),
        ("sdd_text.json", vec![variant("common", None, None, false)]),
        (
            "dtc_help.json",
            vec![
                variant("help", None, Some("ECU-FAMILY-A"), false),
                variant("help", None, Some("ECU-FAMILY-A"), true),
            ],
        ),
        ("vin_decode.json", vec![variant("vin", None, None, false)]),
    ];
    for (name, manifests) in bundles {
        std::fs::write(dir.join(name), Value::Array(manifests).to_string())
            .expect("bundle written");
    }
    dir
}

fn packed() -> (PathBuf, PathBuf) {
    let source = folder();
    let out = temp("file");
    write_pack(&source, &out.join(PACK_FILE_NAME)).expect("packs");
    (source, out)
}

fn card(contents_sha256: &str) -> (String, String) {
    let key = signing_key_from_hex(TEST_SEED).expect("seed is a key");
    let fields = IssueFields {
        issued_to: "Тест Тестенко".into(),
        issued_on: "2026-09-05".into(),
        valid_until: "2026-10-05".into(),
        issue_code: "AB12-CD34".into(),
        issuer: ISSUER_NAME.into(),
        bundles: BTreeMap::from([(PACK_FILE_NAME.to_string(), contents_sha256.to_string())]),
    };
    let public = public_key_hex(&key);
    let stamp = fields.to_stamp(&key_id(&public), &sign(&fields, &key));
    (stamp.to_string(), public)
}

#[test]
fn a_library_file_holds_what_the_folder_held_in_its_pieces() {
    let (source, out) = packed();
    let pack = PackFile::open(&out.join(PACK_FILE_NAME)).expect("opens");
    let names: Vec<&str> = pack
        .contents
        .pieces
        .iter()
        .map(|piece| piece.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec![
            "global",
            "common",
            "programme/PROGRAM-A",
            "programme/PROGRAM-B",
            "help/ECU-FAMILY-A/en",
            "help/ECU-FAMILY-A/ru",
        ]
    );
    let help: Vec<_> = pack
        .contents
        .pieces
        .iter()
        .filter(|piece| piece.kind == PieceKind::Help)
        .map(|piece| {
            (
                piece.module.as_deref(),
                piece.language.as_deref(),
                piece.records,
            )
        })
        .collect();
    assert_eq!(
        help,
        vec![
            (Some("ECU-FAMILY-A"), Some("en"), 1),
            (Some("ECU-FAMILY-A"), Some("ru"), 1)
        ]
    );

    let from_folder = KnowledgeLibrary::load_directory_with(&source, TODAY, &[], false);
    let from_file = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    assert_eq!(from_folder.snapshot().state, LibraryState::Loaded);
    assert_eq!(from_file.snapshot().state, LibraryState::Loaded);
    assert_eq!(from_file.snapshot().records, from_folder.snapshot().records);
    assert_eq!(from_file.snapshot().sources, from_folder.snapshot().sources);
    assert!(from_file.snapshot().records > KnowledgeLibrary::built_in().snapshot().records);
}

#[test]
fn a_piece_changed_after_packing_leaves_nothing_of_the_file_loaded() {
    let (_, out) = packed();
    let path = out.join(PACK_FILE_NAME);
    let mut bytes = std::fs::read(&path).expect("reads");
    let last = bytes.len() - 1;
    bytes[last] ^= 0xFF;
    std::fs::write(&path, bytes).expect("writes");

    let library = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    assert_eq!(library.snapshot().state, LibraryState::Failed);
    assert_eq!(
        library.snapshot().records,
        KnowledgeLibrary::built_in().snapshot().records
    );
}

#[test]
fn the_card_names_the_file_by_the_hash_of_its_contents() {
    let (_, out) = packed();
    let pack = PackFile::open(&out.join(PACK_FILE_NAME)).expect("opens");
    let (stamp, public) = card(&pack.contents_sha256);
    std::fs::write(out.join(ISSUE_STAMP_FILE), stamp).expect("card written");
    let library = KnowledgeLibrary::load_directory_with(&out, TODAY, &[&public], true);
    assert_eq!(library.snapshot().state, LibraryState::Loaded);
    assert_eq!(
        library
            .snapshot()
            .issue
            .as_ref()
            .map(|issue| issue.integrity),
        Some(LibraryIssueIntegrity::Matches)
    );

    // A card over other contents is refused, and nothing of the file loads.
    let (stamp, public) = card(&"0".repeat(64));
    std::fs::write(out.join(ISSUE_STAMP_FILE), stamp).expect("card written");
    let library = KnowledgeLibrary::load_directory_with(&out, TODAY, &[&public], true);
    assert_eq!(library.snapshot().state, LibraryState::Failed);
    assert_eq!(
        library
            .snapshot()
            .issue
            .as_ref()
            .map(|issue| issue.integrity),
        Some(LibraryIssueIntegrity::Mismatch)
    );
    assert_eq!(
        library.snapshot().records,
        KnowledgeLibrary::built_in().snapshot().records
    );
}
