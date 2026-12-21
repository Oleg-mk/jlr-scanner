//! The library as one file (ADR-0048), read by the car: what a folder holds
//! lands in the file's pieces - the overview, global, common, one per
//! programme, the help per language and code - and a library loaded from the
//! file reads at first only what is needed before a car is known, the car's
//! programme when it is described, a code's help when the code is shown; each
//! of those answers as the folder's whole load does. A piece changed after
//! packing is never read in; the card names the file by its contents.
//! Synthetic data only.

use app_contracts::{LibraryIssueIntegrity, LibraryState, VehicleContextInput};
use diagnostic_environment::DiagnosticEnvironmentResolution;
use diagnostic_session::archive::{
    DAMAGED_ARCHIVE, NOTHING_THERE, NOT_A_LIBRARY, NO_LIBRARY_IN_ARCHIVE, NO_LIBRARY_IN_FOLDER,
    OLDER_LIBRARY, TWO_LIBRARIES, UNDER_A_PASSWORD,
};
use diagnostic_session::issue::{
    key_id, public_key_hex, sign, signing_key_from_hex, IssueFields, ISSUER_NAME,
};
use diagnostic_session::pack::{write_pack, Overview, PackFile, PieceKind, PACK_FILE_NAME};
use diagnostic_session::{vehicle_context, KnowledgeLibrary, ISSUE_STAMP_FILE};
use flate2::{write::GzEncoder, Compression};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

const MANIFEST: &str = include_str!("../../../fixtures/knowledge/synthetic/f5_architecture.json");
const TODAY: &str = "2026-09-06";
/// A test key; the application trusts only the owner's, never this one.
const TEST_SEED: &str = "0102030405060708091011121314151617181920212223242526272829303132";
/// As SDD's help bundle names its codes.
const CODE: &str = "U0241";
const MODULE: &str = "ECU-FAMILY-A";

/// A folder of its own for every call: the tests run beside each other, and
/// two that asked at one moment were given the same (2026-12-20).
fn temp(tag: &str) -> PathBuf {
    static CALLS: AtomicU32 = AtomicU32::new(0);
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("prowlone-pack-{tag}-{nanos}-{call}"));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

/// The synthetic manifest under ids of its own, tied to the programmes given
/// (`None`: to any), its source named as a Russian pack's when asked.
fn variant(tag: &str, programmes: Option<&[&str]>, russian: bool) -> Value {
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
    manifest
}

/// A help claim about the code, as SDD's help bundle carries one: which screen
/// the module is given, or what a screen says.
fn help_claim(tag: &str, name: &str, text: &str, russian: bool) -> Value {
    let mut manifest = variant(tag, None, russian);
    let record = &mut manifest["records"][0];
    record["entity"] = json!({"kind": "diagnostic_trouble_code", "id": format!("DTC-{CODE}")});
    record["key"] = json!({"kind": "custom", "name": name});
    record["value"] = json!({"kind": "text", "value": text});
    record["applicability"]["ecu_family"] = json!({"state": "one_of", "values": [MODULE]});
    manifest
}

/// A folder as the exporter writes one: a bundle tied to two programmes, one
/// tied to none, the help in two languages, the VIN tables.
fn folder() -> PathBuf {
    let dir = temp("folder");
    let bundles = [
        (
            "platform.json",
            vec![variant(
                "programmes",
                Some(&["PROGRAM-A", "PROGRAM-B"]),
                false,
            )],
        ),
        ("sdd_text.json", vec![variant("common", None, false)]),
        (
            "dtc_help.json",
            vec![
                help_claim("screen", "sdd_help", "SCREEN_A", false),
                help_claim(
                    "items",
                    "sdd_help_screen_items.SCREEN_A",
                    "LINE_1\u{1F}Check the connector.\nLINE_2\u{1F}Replace the sensor.",
                    false,
                ),
                help_claim(
                    "items",
                    "sdd_help_screen_items.SCREEN_A.rus",
                    "LINE_1\u{1F}Перевірте роз'єм.\nLINE_2\u{1F}Замініть датчик.",
                    true,
                ),
            ],
        ),
        ("vin_decode.json", vec![variant("vin", None, false)]),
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

fn context(programme: &str) -> knowledge::VehicleContext {
    vehicle_context(&VehicleContextInput {
        vehicle_program: programme.to_string(),
        model_year: None,
        powertrain: None,
        variant: None,
        market: None,
        year_breakpoint: None,
    })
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

/// Flip one byte of a piece inside the file.
fn damage(file: &Path, piece_name: &str) {
    let pack = PackFile::open(file).expect("opens");
    let piece = pack.piece(piece_name).expect("the piece is there").clone();
    let mut bytes = std::fs::read(file).expect("reads");
    let contents_length = u64::from_le_bytes(bytes[12..20].try_into().unwrap());
    let at = (20 + contents_length + piece.offset + piece.length / 2) as usize;
    bytes[at] ^= 0xFF;
    std::fs::write(file, bytes).expect("writes");
}

/// One file for an archive: its name, its bytes, whether it is deflated.
type Packed<'a> = (&'a str, &'a [u8], bool);

/// An archive as any packer writes one: the files, the list, the end.
fn archive(files: &[Packed]) -> Vec<u8> {
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for (name, bytes, deflated) in files {
        let mut sum = flate2::Crc::new();
        sum.update(bytes);
        let packed = if *deflated {
            let mut encoder =
                flate2::write::DeflateEncoder::new(Vec::new(), Compression::default());
            encoder.write_all(bytes).expect("packs");
            encoder.finish().expect("packs")
        } else {
            bytes.to_vec()
        };
        // What the two records of a file have in common, from its flags to the
        // length of what is added to its name.
        let mut common = Vec::new();
        common.extend([0u8, 0, if *deflated { 8 } else { 0 }, 0, 0, 0, 0, 0]);
        common.extend(sum.sum().to_le_bytes());
        common.extend((packed.len() as u32).to_le_bytes());
        common.extend((bytes.len() as u32).to_le_bytes());
        common.extend((name.len() as u16).to_le_bytes());
        common.extend([0u8, 0]);
        let at = out.len() as u32;
        out.extend(b"PK\x03\x04\x14\0");
        out.extend(&common);
        out.extend(name.as_bytes());
        out.extend(&packed);
        list.extend(b"PK\x01\x02\x14\0\x14\0");
        list.extend(&common);
        list.extend([0u8; 10]);
        list.extend(at.to_le_bytes());
        list.extend(name.as_bytes());
    }
    let (count, start) = ((files.len() as u16).to_le_bytes(), out.len() as u32);
    out.extend(&list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend(count);
    out.extend(count);
    out.extend((list.len() as u32).to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend([0u8, 0]);
    out
}

/// The library and its card as they are issued, and the key that signed it.
fn issued() -> (Vec<u8>, String, String) {
    let (_, out) = packed();
    let file = out.join(PACK_FILE_NAME);
    let (stamp, public) = card(&PackFile::open(&file).expect("opens").contents_sha256);
    (std::fs::read(file).expect("reads"), stamp, public)
}

fn opened(bytes: &[u8], name: &str, keys: &[&str], enforce: bool) -> KnowledgeLibrary {
    let path = temp("sent").join(name);
    std::fs::write(&path, bytes).expect("writes");
    KnowledgeLibrary::load_directory_with(&path, TODAY, keys, enforce)
}

/// The owner had his copy on the desktop as it was sent, packed, and the
/// window that chose a folder did not show it (2026-12-20).
#[test]
fn a_library_opens_in_the_archive_it_was_sent_in_and_answers_as_its_folder_does() {
    let (library, stamp, public) = issued();
    let folder = temp("unpacked");
    std::fs::write(folder.join(PACK_FILE_NAME), &library).expect("writes");
    std::fs::write(folder.join(ISSUE_STAMP_FILE), &stamp).expect("writes");
    let mut unpacked = KnowledgeLibrary::load_directory_with(&folder, TODAY, &[&public], true);
    let at_start = unpacked.snapshot().records;
    assert!(unpacked.ensure_programme("PROGRAM-A"));
    for (deflated, inside) in [(true, ""), (false, ""), (true, "prowlone-library/")] {
        let (file, beside) = (
            format!("{inside}{PACK_FILE_NAME}"),
            format!("{inside}{ISSUE_STAMP_FILE}"),
        );
        let sent = archive(&[
            (&beside, stamp.as_bytes(), deflated),
            (&file, &library, deflated),
            // What a Mac puts beside each file of its own.
            ("__MACOSX/._library.prowlone", b"shadow", false),
        ]);
        let mut sent = opened(&sent, "prowlone-library.zip", &[&public], true);
        assert_eq!(sent.snapshot().state, LibraryState::Loaded, "{inside}");
        assert_eq!(
            sent.snapshot().issue.as_ref().map(|one| one.integrity),
            Some(LibraryIssueIntegrity::Matches)
        );
        assert_eq!(sent.catalogue(), unpacked.catalogue());
        // Read by the car, as from its folder: the car's part comes with it.
        assert_eq!(sent.snapshot().records, at_start);
        assert!(sent.ensure_programme("PROGRAM-A"));
        assert_eq!(sent.snapshot().records, unpacked.snapshot().records);
        // The help of a code is read by the piece, long after the load.
        let car = context("PROGRAM-A");
        assert_eq!(
            sent.describe_dtc_with_help(CODE, 0, MODULE, &car),
            unpacked.describe_dtc_with_help(CODE, 0, MODULE, &car)
        );
    }
}

#[test]
fn the_librarys_own_file_opens_as_its_folder_does() {
    let (library, stamp, public) = issued();
    let folder = temp("by-file");
    let file = folder.join(PACK_FILE_NAME);
    std::fs::write(&file, &library).expect("writes");
    let without = KnowledgeLibrary::load_directory_with(&file, TODAY, &[&public], true);
    assert_eq!(without.snapshot().state, LibraryState::Failed);
    std::fs::write(folder.join(ISSUE_STAMP_FILE), &stamp).expect("writes");
    let with = KnowledgeLibrary::load_directory_with(&file, TODAY, &[&public], true);
    assert_eq!(with.snapshot().state, LibraryState::Loaded);
}

#[test]
fn an_archive_is_asked_for_the_same_card_as_a_folder() {
    let (library, stamp, public) = issued();
    let integrity = |files: &[Packed]| {
        let sent = opened(&archive(files), "library.zip", &[&public], true);
        assert_eq!(sent.snapshot().state, LibraryState::Failed);
        assert_eq!(
            sent.snapshot().records,
            KnowledgeLibrary::built_in().snapshot().records
        );
        sent.snapshot().issue.as_ref().map(|one| one.integrity)
    };
    assert_eq!(
        integrity(&[(PACK_FILE_NAME, &library, true)]),
        Some(LibraryIssueIntegrity::NoStamp)
    );
    // A card in another folder of the archive is not this library's.
    assert_eq!(
        integrity(&[
            (PACK_FILE_NAME, &library, true),
            ("other/issued_to.json", stamp.as_bytes(), true),
        ]),
        Some(LibraryIssueIntegrity::NoStamp)
    );
    let (other, _) = card(&"0".repeat(64));
    assert_eq!(
        integrity(&[
            (PACK_FILE_NAME, &library, true),
            (ISSUE_STAMP_FILE, other.as_bytes(), true),
        ]),
        Some(LibraryIssueIntegrity::Mismatch)
    );
}

#[test]
fn an_archive_that_is_not_one_of_ours_says_what_is_wrong_with_it() {
    let (library, stamp, _) = issued();
    let whole = archive(&[
        (ISSUE_STAMP_FILE, stamp.as_bytes(), true),
        (PACK_FILE_NAME, &library, true),
    ]);
    let says = |bytes: &[u8], name: &str| {
        let sent = opened(bytes, name, &[], false);
        assert_eq!(sent.snapshot().state, LibraryState::Failed, "{name}");
        sent.snapshot().message.clone()
    };
    // Cut short on its way, at three places; and a byte changed inside it.
    for part in [whole.len() / 3, whole.len() - 30, whole.len() - 4] {
        assert_eq!(says(&whole[..part], "cut.zip"), DAMAGED_ARCHIVE);
    }
    let mut changed = whole.clone();
    let middle = changed.len() / 2;
    changed[middle] ^= 0xFF;
    assert_eq!(says(&changed, "changed.zip"), DAMAGED_ARCHIVE);
    // Another archive, another file, an empty one.
    let photographs = archive(&[("holiday.jpg", b"not a library", false)]);
    assert_eq!(says(&photographs, "photographs.zip"), NO_LIBRARY_IN_ARCHIVE);
    // A copy as they were issued before, in several bundles under its card.
    let older = archive(&[
        ("library/issued_to.json", stamp.as_bytes(), true),
        ("library/platform.json.gz", b"a bundle", false),
    ]);
    assert_eq!(says(&older, "older.zip"), OLDER_LIBRARY);
    assert_eq!(says(b"a letter", "letter.txt"), NOT_A_LIBRARY);
    assert_eq!(says(b"", "empty.zip"), NOT_A_LIBRARY);
    // Two of them, neither nearer the top.
    let two = archive(&[
        ("a/library.prowlone", &library, true),
        ("b/library.prowlone", &library, true),
    ]);
    assert_eq!(says(&two, "two.zip"), TWO_LIBRARIES);
    // Under a password: the first bit of the flags, in the list at the end.
    let mut locked = archive(&[(PACK_FILE_NAME, &library, true)]);
    let listed = locked
        .windows(4)
        .rposition(|window| window == b"PK\x01\x02")
        .expect("the list");
    locked[listed + 8] |= 1;
    assert_eq!(says(&locked, "locked.zip"), UNDER_A_PASSWORD);
}

/// The archive is read where the person left it, at every start: one that was
/// deleted since is said in those words, and so is a folder chosen by mistake.
#[test]
fn a_place_with_no_library_says_so() {
    let says = |path: &Path| {
        let library = KnowledgeLibrary::load_directory_with(path, TODAY, &[], true);
        assert_eq!(library.snapshot().state, LibraryState::Failed);
        assert!(library.snapshot().issue.is_none());
        library.snapshot().message.clone()
    };
    let folder = temp("empty");
    assert_eq!(says(&folder.join("library.zip")), NOTHING_THERE);
    assert_eq!(says(&folder), NO_LIBRARY_IN_FOLDER);
    std::fs::write(folder.join("holiday.jpg"), b"not a library").expect("writes");
    assert_eq!(says(&folder), NO_LIBRARY_IN_FOLDER);
}

/// Two copies in one folder: the one that was chosen is the one opened.
#[test]
fn the_file_chosen_is_the_file_opened() {
    let (library, _, _) = issued();
    let folder = temp("two-files");
    std::fs::write(folder.join("a.prowlone"), b"PROWLONE and no more").expect("writes");
    std::fs::write(folder.join("b.PROWLONE"), &library).expect("writes");
    let state = |name: &str| {
        KnowledgeLibrary::load_directory_with(&folder.join(name), TODAY, &[], false)
            .snapshot()
            .state
    };
    assert_eq!(state("a.prowlone"), LibraryState::Failed);
    assert_eq!(state("b.PROWLONE"), LibraryState::Loaded);
}

#[test]
fn a_library_file_is_read_by_the_car_and_answers_as_the_folder_does() {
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
            "overview",
            "global",
            "common",
            "programme/PROGRAM-A",
            "programme/PROGRAM-B",
            "help/en/U02",
            "help/ru/U02",
        ]
    );
    let help: Vec<_> = pack
        .pieces_of(PieceKind::Help)
        .map(|piece| {
            (
                piece.bucket.as_deref(),
                piece.language.as_deref(),
                piece.records,
            )
        })
        .collect();
    assert_eq!(
        help,
        vec![(Some("U02"), Some("en"), 2), (Some("U02"), Some("ru"), 1)]
    );

    let folder = KnowledgeLibrary::load_directory_with(&source, TODAY, &[], false);
    let mut file = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    assert_eq!(folder.snapshot().state, LibraryState::Loaded);
    assert_eq!(file.snapshot().state, LibraryState::Loaded);
    // Before a car: the overview stands in for what only every programme gives.
    assert_eq!(file.catalogue(), folder.catalogue());
    let at_start = file.snapshot().records;
    assert!(at_start < folder.snapshot().records);

    // The car described: its programme is read in, once.
    assert!(file.ensure_programme("program-a"));
    assert!(!file.ensure_programme("PROGRAM-A"));
    assert!(file.snapshot().records > at_start);
    assert!(file.ensure_programme("PROGRAM-B"));
    assert!(!file.ensure_programme("NO-SUCH-PROGRAMME"));
    // Everything but the help is in the store; the help never is.
    assert_eq!(folder.snapshot().records - file.snapshot().records, 3);

    // A code shown: its help is read then, and says what the folder's says.
    let from_folder = folder.describe_dtc_with_help(CODE, 0, MODULE, &context("PROGRAM-A"));
    let from_file = file.describe_dtc_with_help(CODE, 0, MODULE, &context("PROGRAM-A"));
    assert_eq!(
        from_folder.help,
        vec!["Check the connector.", "Replace the sensor."]
    );
    assert!(from_folder.help_texts.contains_key("rus"));
    assert_eq!(from_file, from_folder);
}

/// Only the car in hand stays in (the owner, 2026-12-21, «Так, лише поточне»):
/// another car described lets the last one's part of the file go, and the
/// library is then what a fresh opening with that car alone would be.
#[test]
fn another_car_described_lets_the_last_ones_part_go() {
    let (source, out) = packed();
    let mut file = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    let alone = |programme: &str| {
        let mut fresh = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
        assert!(fresh.ensure_programme(programme));
        fresh
    };

    assert!(file.keep_only_programme("PROGRAM-A"));
    assert_eq!(file.snapshot(), alone("PROGRAM-A").snapshot());
    // The same car again: nothing is read, nothing let go.
    assert!(!file.keep_only_programme("program-a"));

    // Another car: the first one's part goes, and the answers are the second's.
    assert!(file.keep_only_programme("PROGRAM-B"));
    let b = alone("PROGRAM-B");
    assert_eq!(file.snapshot(), b.snapshot());
    assert_eq!(
        file.describe_dtc_with_help(CODE, 0, MODULE, &context("PROGRAM-B")),
        b.describe_dtc_with_help(CODE, 0, MODULE, &context("PROGRAM-B"))
    );

    // A part read in beside it - a number decoded, say - goes at the next car described.
    assert!(file.ensure_programme("PROGRAM-A"));
    assert!(file.keep_only_programme("PROGRAM-B"));
    assert_eq!(file.snapshot(), b.snapshot());
    // A car the file holds nothing of lets the others go all the same.
    assert!(file.keep_only_programme("NO-SUCH-PROGRAMME"));
    let none = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    assert_eq!(file.snapshot().records, none.snapshot().records);

    // A folder has it all, and nothing is let go.
    let mut folder = KnowledgeLibrary::load_directory_with(&source, TODAY, &[], false);
    let whole = folder.snapshot().clone();
    assert!(!folder.keep_only_programme("PROGRAM-B"));
    assert_eq!(folder.snapshot(), &whole);
}

/// A route once worked out is kept (2026-12-17), and what was loaded is part
/// of the answer: asked for before the car's part of the file was read, it is
/// worked out again after.
#[test]
fn a_kept_route_is_worked_out_again_when_more_of_the_library_is_read() {
    let source = folder();
    for tied_to_no_car in ["sdd_text.json", "vin_decode.json"] {
        std::fs::remove_file(source.join(tied_to_no_car)).expect("the bundle was there");
    }
    let out = temp("route");
    write_pack(&source, &out.join(PACK_FILE_NAME)).expect("packs");
    let mut file = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    let car = knowledge::VehicleContext {
        model_year: Some(2012),
        architecture_generation: Some("ARCH-A".into()),
        variant: Some("VARIANT-A".into()),
        diagnostic_implementation: Some("IMPL-A".into()),
        ..context("PROGRAM-A")
    };
    let module_known = |library: &KnowledgeLibrary| match library
        .route(&car, MODULE, "a.service")
        .expect("a module and a service are a question")
        .as_ref()
    {
        DiagnosticEnvironmentResolution::Indeterminate { partial, .. } => {
            partial.ecu_family.is_some()
        }
        other => panic!("nothing names this service: {other:?}"),
    };
    assert!(!module_known(&file));
    assert!(file.ensure_programme("PROGRAM-A"));
    assert!(module_known(&file), "the answer of before was kept");
}

/// Two of SDD's files write one car's code in small letters; whatever reads
/// them says of the car what the rest of its data says, and offers it once.
#[test]
fn a_car_written_in_small_letters_is_the_same_car() {
    let source = folder();
    std::fs::write(
        source.join("module_presence.json"),
        Value::Array(vec![variant("small", Some(&["program-a"]), false)]).to_string(),
    )
    .expect("bundle written");
    let out = temp("small");
    write_pack(&source, &out.join(PACK_FILE_NAME)).expect("packs");

    let folder = KnowledgeLibrary::load_directory_with(&source, TODAY, &[], false);
    let mut file = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    assert!(file.ensure_programme("PROGRAM-A"));
    let car = context("PROGRAM-A");
    for library in [&folder, &file] {
        let records = library
            .store()
            .query(&knowledge::KnowledgeQuery::for_vehicle(car.clone()).include_indeterminate(true))
            .records;
        assert!(
            records.iter().any(|one| one.record.id.ends_with("-small")),
            "the record written of program-a is about PROGRAM-A"
        );
    }
}

/// The same file as the packer wrote it before 2026-12-16, when it looked for
/// the codes in a form the bundle does not use: all the help in one piece,
/// `other`. The copies issued on 2026-12-15 are packed so.
fn as_packed_before(file: &Path) {
    let bytes = std::fs::read(file).expect("reads");
    let contents_end = 20 + u64::from_le_bytes(bytes[12..20].try_into().unwrap()) as usize;
    let mut contents: Value = serde_json::from_slice(&bytes[20..contents_end]).expect("JSON");
    for piece in contents["pieces"].as_array_mut().expect("pieces") {
        if piece["bucket"] == json!("U02") {
            piece["bucket"] = json!("other");
            piece["name"] = json!(piece["name"].as_str().unwrap().replace("U02", "other"));
        }
    }
    let contents = contents.to_string().into_bytes();
    let mut rewritten = bytes[..12].to_vec();
    rewritten.extend((contents.len() as u64).to_le_bytes());
    rewritten.extend(contents);
    rewritten.extend(&bytes[contents_end..]);
    std::fs::write(file, rewritten).expect("writes");
}

/// The same file with another overview, as a packer of another day wrote it.
fn with_overview(file: &Path, change: impl FnOnce(&mut Overview)) {
    let pack = PackFile::open(file).expect("opens");
    let mut overview = pack.overview().expect("reads").expect("is there");
    change(&mut overview);
    let mut packed = GzEncoder::new(Vec::new(), Compression::default());
    serde_json::to_writer(&mut packed, &overview).expect("writes");
    let packed = packed.finish().expect("packs");

    let bytes = std::fs::read(file).expect("reads");
    let contents_end = 20 + u64::from_le_bytes(bytes[12..20].try_into().unwrap()) as usize;
    let mut contents: Value = serde_json::from_slice(&bytes[20..contents_end]).expect("JSON");
    let pieces = contents["pieces"].as_array_mut().expect("pieces");
    assert_eq!(pieces[0]["name"], json!("overview"));
    let length_before = pieces[0]["length"].as_u64().unwrap();
    pieces[0]["length"] = json!(packed.len());
    pieces[0]["sha256"] = json!(knowledge::sha256_bytes(&packed));
    for piece in &mut pieces[1..] {
        let offset = piece["offset"].as_u64().unwrap() - length_before + packed.len() as u64;
        piece["offset"] = json!(offset);
    }
    let contents = contents.to_string().into_bytes();
    let mut rewritten = bytes[..12].to_vec();
    rewritten.extend((contents.len() as u64).to_le_bytes());
    rewritten.extend(contents);
    rewritten.extend(packed);
    rewritten.extend(&bytes[contents_end + length_before as usize..]);
    std::fs::write(file, rewritten).expect("writes");
}

/// The copies issued before 2026-12-17 hold names of texts among the codes'
/// wordings (`names_a_text`); taken in, only the words are left.
#[test]
fn a_file_packed_with_names_for_wordings_gives_none_of_them() {
    let (_, out) = packed();
    with_overview(&out.join(PACK_FILE_NAME), |overview| {
        let module = Some(MODULE.to_string());
        overview.descriptions.insert(
            format!("DTC-{CODE}"),
            vec![(module.clone(), "SYNTH_14229_DTC_U0241".into())],
        );
        overview.descriptions.insert(
            "DTC-U0100".into(),
            vec![
                (module.clone(), "SYNTH_14229_DTC_U0100".into()),
                (None, "Synthetic generic wording".into()),
            ],
        );
        overview.descriptions_in.insert(
            "DTC-U0100".into(),
            BTreeMap::from([(
                "rus".to_string(),
                vec![(None, "SYNTH_14229_DTC_U0100_RUS".to_string())],
            )]),
        );
    });
    let mut file = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    assert_eq!(file.snapshot().state, LibraryState::Loaded);
    let check = |file: &KnowledgeLibrary| {
        let nameless = file.describe_dtc_with_help(CODE, 0, MODULE, &context("PROGRAM-A"));
        assert_eq!(nameless.description, None);
        assert!(!nameless.help.is_empty(), "the help is still offered");
        let worded = file.describe_dtc("U0100", 0, MODULE);
        assert_eq!(
            worded.description.as_deref(),
            Some("Synthetic generic wording")
        );
        assert_eq!(worded.description_scope.as_deref(), Some("generic"));
        assert!(worded.description_data_texts.is_empty());
        assert_eq!(file.dtc_codes_for(MODULE), ["U0100"]);
    };
    check(&file);
    // The wording moves to the new indexes when a car's part is read in.
    assert!(file.ensure_programme("PROGRAM-A"));
    check(&file);
}

/// ADR-0048, amended 2026-12-16: a check says a code at once and leaves its
/// help unread, also from a file packed before, where that help lies among
/// everybody's; whoever opens the code has it read then, without the library.
#[test]
fn a_codes_help_waits_until_somebody_opens_it_and_then_is_the_folders() {
    let car = context("PROGRAM-A");
    for before in [false, true] {
        let (source, out) = packed();
        if before {
            as_packed_before(&out.join(PACK_FILE_NAME));
        }
        let folder = KnowledgeLibrary::load_directory_with(&source, TODAY, &[], false);
        let file = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
        assert_eq!(file.snapshot().state, LibraryState::Loaded);

        let at_once = file.describe_dtc_at_once(CODE, 0, MODULE, &car);
        assert!(at_once.help_pending, "packed before: {before}");
        assert!(at_once.help.is_empty() && at_once.help_texts.is_empty());

        let shelf = file.help_shelf().expect("a file has its help apart");
        let opened = shelf.help_for(CODE, 0, MODULE, &car).expect("reads");
        let in_folder = folder.describe_dtc_with_help(CODE, 0, MODULE, &car);
        assert!(!in_folder.help_pending);
        assert_eq!(opened.lines, in_folder.help, "packed before: {before}");
        assert_eq!(opened.texts, in_folder.help_texts);

        // Read once, it is at hand: the next time the code comes with it.
        assert_eq!(file.describe_dtc_at_once(CODE, 0, MODULE, &car), in_folder);
    }

    // A folder's help is in memory, and no code waits for it.
    let (source, out) = packed();
    let folder = KnowledgeLibrary::load_directory_with(&source, TODAY, &[], false);
    assert!(folder.help_shelf().is_none());
    assert!(!folder
        .describe_dtc_at_once(CODE, 0, MODULE, &car)
        .help
        .is_empty());
    // Nor does a code the file can have no help for.
    let file = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    assert!(
        !file
            .describe_dtc_at_once("P0301", 0, MODULE, &car)
            .help_pending
    );
}

#[test]
fn a_piece_changed_after_packing_is_never_read_in() {
    // The help piece of one language: the load stands, the code is described
    // without that language's help.
    let (source, out) = packed();
    damage(&out.join(PACK_FILE_NAME), "help/ru/U02");
    let folder = KnowledgeLibrary::load_directory_with(&source, TODAY, &[], false);
    let file = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    assert_eq!(file.snapshot().state, LibraryState::Loaded);
    let described = file.describe_dtc_with_help(CODE, 0, MODULE, &context("PROGRAM-A"));
    assert_eq!(
        described.help,
        folder
            .describe_dtc_with_help(CODE, 0, MODULE, &context("PROGRAM-A"))
            .help
    );
    assert!(!described.help_texts.contains_key("rus"));

    // The code's help in every language: it was not read, which is not the
    // same as a library that says nothing, and it is tried again next time.
    damage(&out.join(PACK_FILE_NAME), "help/en/U02");
    let file = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    let car = context("PROGRAM-A");
    let shelf = file.help_shelf().expect("a file has its help apart");
    assert!(shelf.help_for(CODE, 0, MODULE, &car).is_err());
    assert!(
        file.describe_dtc_at_once(CODE, 0, MODULE, &car)
            .help_pending
    );

    // A programme's piece: the car is described without it, and the failure
    // is said.
    let (_, out) = packed();
    damage(&out.join(PACK_FILE_NAME), "programme/PROGRAM-A");
    let mut file = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    let at_start = file.snapshot().records;
    assert!(file.ensure_programme("PROGRAM-A"));
    assert_eq!(file.snapshot().records, at_start);
    assert_eq!(file.snapshot().manifests_failed, 1);

    // A piece read at load: nothing of the file is loaded.
    let (_, out) = packed();
    damage(&out.join(PACK_FILE_NAME), "common");
    let file = KnowledgeLibrary::load_directory_with(&out, TODAY, &[], false);
    assert_eq!(file.snapshot().state, LibraryState::Failed);
    assert_eq!(
        file.snapshot().records,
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
