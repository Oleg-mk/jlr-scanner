//! Export the SDD-derived knowledge as F5 manifest bundles for the application.
//!
//! The SDD tree is never committed and never a runtime dependency; what the
//! application loads is the knowledge base itself, as JSON manifests. This
//! example walks one or more locally extracted SDD roots, ingests every file
//! the F9 adapters understand — validating the whole set as one store, exactly
//! as the application will — and writes one JSON bundle per adapter kind into
//! the output directory. A bundle is a JSON array of manifests; the
//! application accepts single manifests and bundles alike.
//!
//! Model-year ranges are derived the way `resolve_model_years` does it: pass
//! one observes every breakpoint marker the platform and DID documents
//! declare, pass two ingests with the resulting timeline (ADR-0011).
//!
//! Usage: `cargo run -p sdd-ingest --example export_manifests --
//! [--procedures <folder>] [--diagnosis <folder>] [--causes <folder>]
//! [--stop-start <folder>] [--gearbox <folder>] [--fuel-trims <folder>]
//! [--adblue <folder>] [--crash-record <folder>] [--alarm-memory <folder>]
//! [--timing-chain <folder>] [--terrain-modes <folder>] [--live-lists <folder>]
//! [--code-names <folder>] <out dir> <root>...`
//!
//! SDD's service procedures are told in reviewed words (`ADR-0051`), which
//! are kept with the library and not in the tree. `--procedures` names the
//! folder they are in: `words.json`, and in `texts` the items of SDD's text
//! database the procedures are read by. Without it none is exported.
//!
//! SDD's rules of diagnosis (`ADR-0053`) are kept the same way. `--diagnosis`
//! names their folder: `rules` with the maps and the shared lists under the
//! names the model-years' files call them by, `EN` and `RU` with those files
//! and the list of complaints, and `words.json`. What of the advice has no
//! reviewed name yet is written there into `names-to-write.json`.
//!
//! The possible causes of the codes (`ADR-0054`) are read from the same help
//! documents as SDD's screens. `--causes` names the folder of their reviewed
//! words, `words.json`; what has none yet is written there into
//! `rows-to-write.json`. Without it none is exported.
//!
//! SDD's check of the stop-start system (`ADR-0055`) is read from its two
//! tables. `--stop-start` names the folder they are in, with the reviewed
//! `words.json` beside them. Without it none is exported.
//!
//! What its check of the automatic gearbox goes by (`ADR-0057`) - the clutches,
//! the limits, the lessons - is in no table of SDD's. `--gearbox` names the
//! folder of the reviewed `check.json` that says it, of `wear.json` that says
//! what an older gearbox is checked for, and of `gears.json` that says how the
//! gears are gone through; which cars have which, and how an older one is
//! taught, is read from the menus. Without it none is exported.
//!
//! Its check of the mixture (`ADR-0058`) is handed in the same way:
//! `--fuel-trims` names the folder of a `check.json` with the kinds of answer,
//! which engines keep which kind of memory, and what may be wrong.
//!
//! Its checks of the exhaust fluid (`ADR-0059`) go by a table of the tanks.
//! `--adblue` names the folder it is in, with a `check.json` that says what is
//! asked for and what it is held against.
//!
//! What the airbags' module remembers of a crash (`ADR-0060`) SDD's data
//! describe for each model-year anew. `--crash-record` names the folder of a
//! `check.json` with the few kinds of record there are, and which is whose.
//!
//! So do they what set the alarm off (`ADR-0065`). `--alarm-memory` names the
//! folder of a `check.json` with the few ways it is asked for and laid out;
//! which car is asked in which, the menus say.
//!
//! Its check of the timing chain (`ADR-0067`) goes by a table of the software
//! it knows. `--timing-chain` names the folder of that table, `software.xml`,
//! with a `check.json` of what is asked for and the limits beside it.
//!
//! How far a car was driven in each of its modes for rough ground (`ADR-0068`)
//! a program of SDD's reads. `--terrain-modes` names the folder of a
//! `check.json` with the numbers it asks for and the cars that have fewer
//! modes; which cars are asked, the menus say.
//!
//! What SDD draws live, and what of it goes with each fault code (`ADR-0061`),
//! is handed in by `--live-lists`: a folder with a file for each programme in
//! `lists`, and `words.json` with the Ukrainian of the names and the states.
//! How each number is read is said by the scales of the corpus.
//!
//! The names of the codes SDD gives in English and in Russian only. Their
//! Ukrainian (`ADR-0034`, amended 2027-01-01) is handed in by `--code-names`:
//! the folder of a reviewed `words.json`, the English name to the Ukrainian.

use knowledge::{
    sha256_bytes, AdBlueParts, AlarmMemoryParts, ContentFingerprint, CrashRecordParts,
    DimensionConstraint, FuelTrimParts, IngestionAdapter, IngestionBatch, JsonManifestAdapter,
    KnowledgeError, KnowledgeStore, RedistributionStatus, SourceId, SourceRecord, SourceType,
    TerrainModesParts, TimingChainParts,
};
use sdd_ingest::{
    ccf_document_qualification, is_text_item_id, AdBlueExcepted, AdBlueShelf, AlarmMemoryAsked,
    AlarmMemoryShelf, BatteryFormatting, CanLinkMonitorAdapter, CarList, CauseShelf, CauseWords,
    CcfAdapter, ComplaintListAdapter, ConfigurationMenuAdapter, ConverterCatalogue,
    CrashRecordKind, CrashRecordShelf, DiagnosisLeftOut, DiagnosisWords, DiagnosisYear,
    DiagnosticAdviceAdapter, DidFormattingAdapter, DtcDescriptionAdapter, DtcFaultTypeAdapter,
    DtcHelpAdapter, FuelTrimMemory, FuelTrimShelf, GearboxShelf, GearboxWearShelf, GearsShelf,
    IvsLineageAdapter, LeftOut, LiveKin, LiveLeftOut, LiveListAdapter, LiveWords,
    ModelYearTimeline, ModuleAccessAdapter, ModuleDefinitionAdapter, ModuleLayouts,
    ModuleTextAdapter, NamesInWords, OdstInfoAdapter, PlatformAdapter, ProcedureOffers,
    ProcedureWords, RoutineProfileAdapter, RuleShelf, ScreenLookup, ServiceProcedureAdapter,
    StopStartAdapter, StopStartWords, TerrainModesExcepted, TerrainModesShelf, TextLookup,
    TimingChainShelf, VariantQualifiersAdapter, VinDecodeAdapter, ADBLUE_PARSER_ID,
    ADBLUE_PARSER_VERSION, ALARM_MEMORY_PARSER_ID, ALARM_MEMORY_PARSER_VERSION, CLUSTER_ODOMETER,
    CRASH_RECORD_PARSER_ID, CRASH_RECORD_PARSER_VERSION, DIAGNOSIS_PARSER_ID,
    DIAGNOSIS_PARSER_VERSION, DTC_HELP_LANGUAGE_RUSSIAN, FAULT_CAUSES_PARSER_ID,
    FAULT_CAUSES_PARSER_VERSION, FUEL_TRIM_PARSER_ID, FUEL_TRIM_PARSER_VERSION, GEARBOX_PARSER_ID,
    GEARBOX_PARSER_VERSION, GEARBOX_WEAR_PARSER_ID, GEARBOX_WEAR_PARSER_VERSION, GEARS_PARSER_ID,
    GEARS_PARSER_VERSION, LIVE_LIST_PARSER_ID, LIVE_LIST_PARSER_VERSION, PARAMETER_TEXT_NAMESPACE,
    STOP_START_PARSER_ID, STOP_START_PARSER_VERSION, TERRAIN_MODES_PARSER_ID,
    TERRAIN_MODES_PARSER_VERSION, TIMING_CHAIN_PARSER_ID, TIMING_CHAIN_PARSER_VERSION,
    YEAR_BREAKPOINT_DIMENSION,
};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Default)]
struct Corpus {
    platforms: Vec<Found>,
    converters: Vec<Found>,
    snapshots: Vec<Found>,
    /// The same converters and formatting files from the Russian pack
    /// (`ADR-0034`, amended 2026-10-03): the parameter and state names in
    /// Russian, joined to the English by structure.
    converters_rus: Vec<Found>,
    snapshots_rus: Vec<Found>,
    dtc_help: Vec<Found>,
    /// The same help documents from the Russian pack (`ADR-0034`): text
    /// only, the selections come from the English ones.
    dtc_help_rus: Vec<Found>,
    dtc_index: Vec<Found>,
    /// The two description indexes from the Russian pack (`ADR-0034`,
    /// amended); the fault types already come in every language from the
    /// text database.
    dtc_index_rus: Vec<Found>,
    odst: Vec<Found>,
    /// The same self-test documents from the Russian pack (`ADR-0034`).
    odst_rus: Vec<Found>,
    /// JLR's IVS part lineage: which software belongs to which assembly
    /// (ADR-0033).
    ivs: Vec<Found>,
    link_monitor: Vec<Found>,
    vin: Vec<Found>,
    module_text: Vec<Found>,
    /// The car configuration descriptions (ADR-0028).
    ccf: Vec<Found>,
    /// The per-module indexes: what each module declares it will accept
    /// (ADR-0035). One file per module per programme-year.
    mdx: Vec<Found>,
    /// The module definitions of one programme-year, `<PROGRAM>_<YEAR>/
    /// <MODULE>.xml`: the qualifier each definition is selected by.
    module_definitions: Vec<Found>,
    /// SDD's configuration menus, `CONFIG_MENU_*.xml`: the qualifier each
    /// configure-module procedure is offered under.
    menus: Vec<Found>,
    /// SDD's run profiles, `MDX_PROFILE_*.xml`: how it runs each routine of
    /// a programme-year (`ADR-0036`, 2026-12-19).
    run_profiles: Vec<Found>,
    /// The screens SDD's procedures put before a person, `Message/*.xml`.
    screens: Vec<Found>,
    /// SDD's own list of documents per car, `VEHICLE_MANIFEST.xml`.
    vehicle_manifest: Option<Found>,
    /// Every item of SDD's text database, for the configuration's titles
    /// and options.
    texts: Vec<Found>,
}

/// A corpus file and where it sits relative to the root it was found under,
/// which is what the source locator records.
struct Found {
    path: PathBuf,
    relative: String,
}

/// The language a corpus root is in, from its name: SDD ships one folder per
/// language, `COMMON_SDD_DATA_DTC_HELP_LANG_EN`, `..._LANG_RU`. English and
/// a root that names no language are read as English; Russian is read for
/// the help text alone (`ADR-0034`); any other language is left where it is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RootLanguage {
    English,
    Russian,
    Other,
}

fn root_language(root: &Path) -> RootLanguage {
    let name = root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("");
    match name.rsplit_once("_LANG_") {
        None => RootLanguage::English,
        Some((_, "EN")) => RootLanguage::English,
        Some((_, "RU")) => RootLanguage::Russian,
        Some(_) => RootLanguage::Other,
    }
}

fn walk(root: &Path, dir: &Path, corpus: &mut Corpus) -> std::io::Result<()> {
    let language = root_language(root);
    if language == RootLanguage::Other {
        return Ok(());
    }
    let mut entries: Vec<_> = std::fs::read_dir(dir)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            walk(root, &path, corpus)?;
            continue;
        }
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_string();
        let parent = path
            .parent()
            .and_then(|value| value.file_name())
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_string();
        let is_xml = name.to_ascii_lowercase().ends_with(".xml");
        if !is_xml {
            continue;
        }
        let relative = format!(
            "{}/{}",
            root.file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("root"),
            path.strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/")
        );
        let found = Found { path, relative };
        // A Russian root has the same file names as the English one; only
        // the per-code help documents are taken from it, and the index
        // files beside them are left, because the English ones carry the
        // descriptions and the selections.
        if language == RootLanguage::Russian {
            if name.starts_with("rdsDtcHelp") {
                corpus.dtc_help_rus.push(found);
            } else if parent == "rds-odst-info" {
                corpus.odst_rus.push(found);
            } else if matches!(
                name.as_str(),
                "dtcDescriptions.xml" | "dtcModuleDescriptions.xml"
            ) {
                corpus.dtc_index_rus.push(found);
            } else if parent == "Converters" {
                corpus.converters_rus.push(found);
            } else if parent == "Snapshot" {
                corpus.snapshots_rus.push(found);
            }
            continue;
        }
        if name.starts_with("PLATFORM_") {
            corpus.platforms.push(found);
        } else if parent == "Converters" {
            corpus.converters.push(found);
        } else if parent == "Snapshot" {
            corpus.snapshots.push(found);
        } else if parent == "Message" {
            corpus.screens.push(found);
        } else if name.starts_with("rdsDtcHelp") {
            corpus.dtc_help.push(found);
        } else if matches!(
            name.as_str(),
            "dtcDescriptions.xml" | "dtcModuleDescriptions.xml" | "dtcFaultTypes.xml"
        ) {
            corpus.dtc_index.push(found);
        } else if parent == "rds-odst-info" {
            corpus.odst.push(found);
        } else if parent == "IVS" {
            corpus.ivs.push(found);
        } else if name == "CANLinkMonitorData.xml" {
            corpus.link_monitor.push(found);
        } else if name == "VINDecode.xml" {
            corpus.vin.push(found);
        } else if name.starts_with("CCF_DATA_") {
            corpus.ccf.push(found);
        } else if name.starts_with("MDX_PROFILE_") {
            corpus.run_profiles.push(found);
        } else if name == "VEHICLE_MANIFEST.xml" {
            corpus.vehicle_manifest = Some(found);
        } else if name.starts_with("MDX_") {
            corpus.mdx.push(found);
        } else if name.starts_with("CONFIG_MENU_") {
            corpus.menus.push(found);
        } else if is_programme_year_directory(&parent) {
            corpus.module_definitions.push(found);
        } else if is_text_item_id(name.trim_end_matches(".xml")) {
            corpus.module_text.push(found);
        } else if name.starts_with('@') && parent.starts_with('@') {
            corpus.texts.push(found);
        }
    }
    Ok(())
}

fn slug(text: &str) -> String {
    let slug: String = text
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    slug.trim_matches('-').to_string()
}

/// The same source identity the F9 examples construct, so records exported
/// here carry the ids and locators the F9 documents describe.
fn source(found: &Found, text: &str) -> Result<SourceRecord, KnowledgeError> {
    source_in(found, text, None)
}

/// The same, for a file from a pack in another language: the id and the
/// title name the language, so the Russian `rdsDtcHelp0x0000.xml` is a
/// source of its own beside the English one and their records cannot
/// collide.
/// The source of one module index. Its file name repeats across every
/// programme-year — `MDX_PCM.xml` sits in fifty-three directories — so the
/// directory joins the identifier, or the fifty-third would silently replace
/// the first.
fn mdx_source(found: &Found, text: &str) -> Result<SourceRecord, KnowledgeError> {
    let mut source = source(found, text)?;
    let directory = found
        .path
        .parent()
        .and_then(|path| path.file_name())
        .and_then(|value| value.to_str())
        .unwrap_or("unknown");
    let stem = found
        .path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("unknown");
    source.id = SourceId::new(format!("sdd-169-{}-{}", slug(directory), slug(stem)))?;
    source.title = format!("SDD {directory} {stem}");
    Ok(source)
}

/// The programme and the model-year marker a module index belongs to, by the
/// directory it sits in. The document itself names neither, and guessing
/// from its contents is not possible — so one in a directory neither SDD's
/// own list nor its name places is skipped rather than ingested against the
/// wrong car.
fn mdx_qualification(found: &Found, pairing: &Pairing) -> Option<(String, String)> {
    pairing.car(found.path.parent()?.file_name()?.to_str()?)
}

/// `X150_201000` as `X150` and `MY10`.
fn programme_year(directory: &str) -> Option<(String, String)> {
    let (program, year) = directory.rsplit_once('_')?;
    if program.is_empty() || year.len() != 6 || !year.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((program.to_string(), format!("MY{}", &year[2..4])))
}

/// The programme-years a record is qualified to, each programme with each
/// marker; none where it names no programme or no marker.
fn programme_years(applicability: &knowledge::Applicability) -> Vec<(String, String)> {
    let named = |constraint: Option<&knowledge::DimensionConstraint>| match constraint {
        Some(knowledge::DimensionConstraint::OneOf { values }) => values.to_vec(),
        _ => Vec::new(),
    };
    let markers = named(applicability.other.get(YEAR_BREAKPOINT_DIMENSION));
    named(Some(&applicability.vehicle_program))
        .into_iter()
        .flat_map(|program| {
            markers
                .iter()
                .map(move |marker| (program.clone(), marker.clone()))
        })
        .collect()
}

/// The module a module index is of, by its file name: `MDX_PCM_D.xml` is the
/// PCM's.
fn file_module(found: &Found) -> Option<String> {
    let stem = found.path.file_stem()?.to_str()?;
    let module = stem.strip_prefix("MDX_")?.split('_').next()?;
    (!module.is_empty()).then(|| module.to_string())
}

/// The module SDD's header names, `<SHORTNAME>`.
fn header_module(text: &str) -> Option<String> {
    let document = roxmltree::Document::parse(text).ok()?;
    document
        .descendants()
        .find(|node| node.has_tag_name("SHORTNAME"))
        .and_then(|node| node.text())
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fuel {
    Diesel,
    Petrol,
}

/// The fuel an engine-controller document is of, from SDD's file name:
/// `MDX_PCM_D…` diesel, `MDX_PCM_P…` petrol, the plain `MDX_PCM` neither.
fn pcm_fuel(stem: &str) -> Option<Fuel> {
    if stem.starts_with("MDX_PCM_D") {
        Some(Fuel::Diesel)
    } else if stem.starts_with("MDX_PCM_P") {
        Some(Fuel::Petrol)
    } else {
        None
    }
}

/// What one programme-year says of its engines: the engine of every PCM
/// definition (`<PROGRAM>_<YEAR>/PCM.xml`), and the engines under which
/// its configuration menu runs each document's routines (the profile names
/// a routine's document, the menu item that runs it its engine).
#[derive(Default)]
struct PcmEngines {
    engines: BTreeSet<String>,
    by_document: BTreeMap<String, BTreeSet<String>>,
}

/// Which run profile and which configuration menu a programme-year's folder
/// goes with, as SDD's own list of documents per car says it. Most share the
/// folder's name; a later year can keep an earlier one's profile
/// (`X250_201000` runs by `MDX_PROFILE_X250.xml`), and the cars built in
/// another country keep the profile of the car they are built from.
#[derive(Default)]
struct Pairing {
    by_folder: BTreeMap<String, BTreeMap<String, String>>,
    /// The programme and the marker of the cars each folder serves.
    cars: BTreeMap<String, (String, String)>,
    /// The variants SDD's list names for each folder, each by what the list
    /// states of it in the words its menus ask by: the engine, its
    /// capacity, and the values it maps.
    variants: BTreeMap<String, Vec<BTreeMap<String, String>>>,
}

impl Pairing {
    fn read(text: &str) -> Result<Self, roxmltree::Error> {
        let document = roxmltree::Document::parse(text)?;
        let mut by_folder: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        let mut folder_of: BTreeMap<String, String> = BTreeMap::new();
        for car in document
            .descendants()
            .filter(|node| node.has_tag_name("manifest"))
        {
            let files: BTreeMap<&str, &str> = car
                .children()
                .filter(|node| node.has_tag_name("file"))
                .filter_map(|file| Some((file.attribute("type")?, file.text()?.trim())))
                .collect();
            let Some(folder) = files
                .get("XML_MODULE_DATA_PATH")
                .map(|path| path.trim_matches('/'))
            else {
                continue;
            };
            if let Some(id) = car.attribute("id") {
                folder_of.insert(id.to_string(), folder.to_string());
            }
            let documents = by_folder.entry(folder.to_string()).or_default();
            for (kind, prefix) in [
                ("XML_MDX_PROFILE", "MDX_PROFILE"),
                ("XML_CONFIG_MENU", "CONFIG_MENU"),
            ] {
                if let Some(name) = files.get(kind).filter(|name| name.starts_with(prefix)) {
                    documents
                        .entry(prefix.to_string())
                        .or_insert_with(|| name.to_string());
                }
            }
        }
        // Each car of the list names itself and its set of documents: that,
        // and not the folder's name, says which car a folder is of. The two
        // differ where a name is older than the car - the Discovery 3 of
        // `MY05` reads `L319_200400`, the XK of `MY06_5` reads `X150_200650`.
        let mut cars: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
        let mut variants: BTreeMap<String, Vec<BTreeMap<String, String>>> = BTreeMap::new();
        for variant in document
            .descendants()
            .filter(|node| node.has_tag_name("variant"))
        {
            let child = |name: &str| variant.children().find(|node| node.has_tag_name(name));
            let (Some(qualifier), Some(manifest)) = (child("qualifier"), child("file_manifest"))
            else {
                continue;
            };
            if let Some(folder) = manifest.attribute("id").and_then(|id| folder_of.get(id)) {
                let mut stated: BTreeMap<String, String> = qualifier
                    .children()
                    .filter(|node| node.has_tag_name("qual"))
                    .filter_map(|qual| {
                        Some((
                            sdd_ingest::qualifier_name(qual.attribute("type")?),
                            qual.attribute("value")?.trim().to_string(),
                        ))
                    })
                    .collect();
                stated.extend(
                    variant
                        .children()
                        .filter(|node| node.has_tag_name("qualifier_map"))
                        .filter_map(|map| {
                            Some((
                                map.attribute("id")?.trim().to_string(),
                                map.attribute("id_value")?.trim().to_string(),
                            ))
                        }),
                );
                variants.entry(folder.clone()).or_default().push(stated);
            }
            if let (Some(model), Some(year), Some(folder)) = (
                qualifier.attribute("model"),
                qualifier.attribute("year"),
                manifest.attribute("id").and_then(|id| folder_of.get(id)),
            ) {
                cars.entry(folder.clone())
                    .or_default()
                    .insert((model.trim().to_string(), year.trim().to_string()));
            }
        }
        Ok(Self {
            by_folder,
            variants,
            // A folder two cars share is of neither alone.
            cars: cars
                .into_iter()
                .filter(|(_, cars)| cars.len() == 1)
                .filter_map(|(folder, cars)| Some((folder, cars.into_iter().next()?)))
                .collect(),
        })
    }

    /// The car a programme-year's folder is of: SDD's own list says, and the
    /// folder's name only where the list is not there or has no such folder.
    fn car(&self, folder: &str) -> Option<(String, String)> {
        self.cars
            .get(folder)
            .cloned()
            .or_else(|| programme_year(folder))
    }

    /// What SDD's list of cars states of every variant of a model-year.
    fn variants_of(&self, program: &str, marker: &str) -> Vec<BTreeMap<String, String>> {
        self.cars
            .iter()
            .filter(|(_, (model, year))| {
                model.eq_ignore_ascii_case(program) && year.eq_ignore_ascii_case(marker)
            })
            .filter_map(|(folder, _)| self.variants.get(folder))
            .flatten()
            .cloned()
            .collect()
    }

    /// The document of `prefix` that goes with a programme-year's folder:
    /// the one SDD's list names, or the one of the folder's name where the
    /// list is not there.
    fn document(&self, directory: &Path, prefix: &str) -> Option<PathBuf> {
        let parent = directory.parent()?;
        let folder = directory.file_name()?.to_str()?;
        match self.by_folder.get(folder) {
            Some(documents) => {
                let path = parent.join(documents.get(prefix)?);
                path.exists().then_some(path)
            }
            None => paired_document(parent, prefix, folder),
        }
    }

    /// The menu of a programme-year's folder. SDD keeps the menus of its
    /// older cars in another folder of its data than the cars' own, so one
    /// its list names and the cars' folder does not hold is looked for by
    /// that name among every menu found. Until 2026-12-19 it was looked for
    /// beside the cars only, and five older cars had no menu at all.
    fn menu(&self, directory: &Path, menus: &[Found]) -> Option<PathBuf> {
        if let Some(path) = self.document(directory, "CONFIG_MENU") {
            return Some(path);
        }
        let folder = directory.file_name()?.to_str()?;
        let name = self.by_folder.get(folder)?.get("CONFIG_MENU")?;
        menus
            .iter()
            .map(|found| &found.path)
            .find(|path| {
                path.file_name()
                    .and_then(|value| value.to_str())
                    .is_some_and(|file| file.eq_ignore_ascii_case(name))
            })
            .cloned()
    }
}

impl PcmEngines {
    fn read(directory: &Path, pairing: &Pairing, menus: &[Found]) -> Self {
        let mut found = Self::default();
        if let Ok(text) = std::fs::read_to_string(directory.join("PCM.xml")) {
            if let Ok(document) = roxmltree::Document::parse(&text) {
                for qual in document
                    .descendants()
                    .filter(|node| node.has_tag_name("qual"))
                {
                    if qual
                        .attribute("type")
                        .is_some_and(|kind| kind.eq_ignore_ascii_case("type"))
                    {
                        if let Some(value) = qual
                            .attribute("value")
                            .map(str::trim)
                            .filter(|v| !v.is_empty())
                        {
                            found.engines.insert(value.to_string());
                        }
                    }
                }
            }
        }
        let (Some(profile), Some(menu)) = (
            pairing.document(directory, "MDX_PROFILE"),
            pairing.menu(directory, menus),
        ) else {
            return found;
        };
        let (Ok(profile), Ok(menu)) = (
            std::fs::read_to_string(profile),
            std::fs::read_to_string(menu),
        ) else {
            return found;
        };
        let (Ok(profile), Ok(offers)) = (
            roxmltree::Document::parse(&profile),
            ProcedureOffers::read(&menu),
        ) else {
            return found;
        };
        // The variants SDD's list of cars names for this folder: an engine a
        // document serves is the engine of a variant the menu offers one of
        // the document's routines to, by SDD's own rule for a menu item -
        // the conditions of its headings with its own, one turned round
        // where the menu turns it. Until 2026-12-19 only the engine an item
        // itself named was taken, as it stood: the hybrid, which the menu
        // asks for by its powertrain and not by its engine, got none of the
        // diesel controller's routines.
        let folder = directory
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        let variants = pairing.variants.get(folder).cloned().unwrap_or_default();
        for routine in profile
            .descendants()
            .filter(|node| node.has_tag_name("run_routine"))
        {
            let definition = routine
                .descendants()
                .find(|node| node.has_tag_name("definition"))
                .and_then(|node| node.text())
                .map(|text| text.trim().trim_end_matches(".xml").to_string());
            let (Some(id), Some(definition)) = (routine.attribute("id"), definition) else {
                continue;
            };
            for variant in &variants {
                let Some(engine) = variant.get(sdd_ingest::ENGINE_QUALIFIER) else {
                    continue;
                };
                if offers.offered_to(id.trim(), variant) {
                    found
                        .by_document
                        .entry(definition.clone())
                        .or_default()
                        .insert(engine.clone());
                }
            }
        }
        found
    }

    /// The engines a document of this fuel serves: the programme-year's
    /// engines of that fuel, and any its menu runs the document's routines
    /// under. Empty when the year names no engine at all.
    fn served(&self, fuel: Fuel, stem: &str) -> BTreeSet<String> {
        let mut served: BTreeSet<String> = self
            .engines
            .iter()
            .filter(|engine| {
                engine.to_ascii_uppercase().contains("DIESEL") == (fuel == Fuel::Diesel)
            })
            .cloned()
            .collect();
        if let Some(engines) = self.by_document.get(stem) {
            served.extend(engines.iter().cloned());
        }
        served
    }
}

/// The document of a programme-year's folder among the documents beside the
/// folders: `MDX_PROFILE_L319_201000.xml` for `L319_201000`, or the bare
/// `MDX_PROFILE_L319.xml` for the earliest folder of the programme that has
/// no document of its own.
fn paired_document(parent: &Path, prefix: &str, folder: &str) -> Option<PathBuf> {
    let exact = parent.join(format!("{prefix}_{folder}.xml"));
    if exact.exists() {
        return Some(exact);
    }
    let (program, _) = folder.rsplit_once('_')?;
    let base = parent.join(format!("{prefix}_{program}.xml"));
    if !base.exists() {
        return None;
    }
    let mut folders: Vec<String> = std::fs::read_dir(parent)
        .ok()?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
        .filter(|name| {
            name.rsplit_once('_')
                .is_some_and(|(prefix_program, year)| prefix_program == program && year.len() == 6)
        })
        .collect();
    folders.sort();
    let first = folders
        .into_iter()
        .find(|name| !parent.join(format!("{prefix}_{name}.xml")).exists())?;
    (first == folder).then_some(base)
}

/// A directory named as SDD names a programme-year, `L319_201000`: what the
/// module definitions sit in.
fn is_programme_year_directory(directory: &str) -> bool {
    match directory.rsplit_once('_') {
        Some((program, year)) => {
            !program.is_empty()
                && program.bytes().all(|b| b.is_ascii_alphanumeric())
                && year.len() == 6
                && year.bytes().all(|b| b.is_ascii_digit())
        }
        None => false,
    }
}

/// The configuration description beside a configuration menu, with the
/// same suffix: `CONFIG_MENU_L319_201000.xml` and `CCF_DATA_L319_201000.xml`.
/// It states the programme and marker the menu does not.
fn menu_qualification(found: &Found) -> Option<(String, String)> {
    let name = found.path.file_name()?.to_str()?;
    let suffix = name.strip_prefix("CONFIG_MENU_")?;
    let beside = found.path.with_file_name(format!("CCF_DATA_{suffix}"));
    let text = std::fs::read_to_string(beside).ok()?;
    ccf_document_qualification(&text).ok()
}

fn source_in(
    found: &Found,
    text: &str,
    language: Option<&str>,
) -> Result<SourceRecord, KnowledgeError> {
    let stem = found
        .path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("unknown");
    let (id, title) = match language {
        Some(code) => (
            format!("sdd-169-{}-{code}", slug(stem)),
            format!("SDD {stem} ({code})"),
        ),
        None => (format!("sdd-169-{}", slug(stem)), format!("SDD {stem}")),
    };
    source_record(id, title, found.relative.clone(), text.as_bytes())
}

fn source_record(
    id: String,
    title: String,
    locator: String,
    content: &[u8],
) -> Result<SourceRecord, KnowledgeError> {
    Ok(SourceRecord {
        id: SourceId::new(id)?,
        title,
        source_type: SourceType::Documented,
        origin: "Jaguar Land Rover SDD 169.00.001".into(),
        source_locator: locator,
        content_fingerprint: Some(ContentFingerprint::sha256(sha256_bytes(content))?),
        acquired_on: Some("2026-09-02".into()),
        declared_vehicle_programs: vec![],
        provenance: "Extracted from the official installer; see docs/research/sdd/PROVENANCE.md"
            .into(),
        // SDD content is not redistributable; only derived claims are retained.
        redistribution_status: RedistributionStatus::RestrictedMetadataOnly,
        notes: None,
    })
}

/// The manifests the application carries built in, in the order it loads
/// them; the exporter's store starts with the same so that what is exported
/// validates the way it will load.
const BUILT_IN_MANIFESTS: [(&str, &str); 9] = [
    (
        "mongoose_jlr_route_bindings.json",
        include_str!("../../../fixtures/knowledge/documented/mongoose_jlr_route_bindings.json"),
    ),
    (
        "x250_ccp_route.json",
        include_str!("../../../fixtures/knowledge/documented/x250_ccp_route.json"),
    ),
    (
        "iso15765_normal_fixed_addressing.json",
        include_str!(
            "../../../fixtures/knowledge/documented/iso15765_normal_fixed_addressing.json"
        ),
    ),
    (
        "mongoose_jlr_relayed_routes.json",
        include_str!("../../../fixtures/knowledge/documented/mongoose_jlr_relayed_routes.json"),
    ),
    (
        "mongoose_jlr_network_addressed_routes.json",
        include_str!(
            "../../../fixtures/knowledge/documented/mongoose_jlr_network_addressed_routes.json"
        ),
    ),
    (
        "mongoose_jlr_kline_routes.json",
        include_str!("../../../fixtures/knowledge/documented/mongoose_jlr_kline_routes.json"),
    ),
    (
        "kline_fault_memory_methods.json",
        include_str!("../../../fixtures/knowledge/documented/kline_fault_memory_methods.json"),
    ),
    (
        "module_second_names.json",
        include_str!("../../../fixtures/knowledge/documented/module_second_names.json"),
    ),
    (
        "normal_fixed_tester_address.json",
        include_str!("../../../fixtures/knowledge/documented/normal_fixed_tester_address.json"),
    ),
];

struct Bundle {
    file: flate2::write::GzEncoder<std::io::BufWriter<std::fs::File>>,
    name: String,
    manifests: usize,
    records: usize,
}

impl Bundle {
    /// Written packed (ADR-0023): the same records, a twentieth of the bytes.
    fn create(out: &Path, name: &str) -> std::io::Result<Self> {
        let name = knowledge::manifest_file::compressed_name(name);
        let mut file = flate2::write::GzEncoder::new(
            std::io::BufWriter::new(std::fs::File::create(out.join(&name))?),
            flate2::Compression::default(),
        );
        file.write_all(b"[")?;
        Ok(Self {
            file,
            name,
            manifests: 0,
            records: 0,
        })
    }

    fn push(&mut self, batch: &IngestionBatch) -> Result<(), Box<dyn std::error::Error>> {
        if self.manifests > 0 {
            self.file.write_all(b",\n")?;
        }
        serde_json::to_writer(&mut self.file, batch)?;
        self.manifests += 1;
        self.records += batch.records.len();
        Ok(())
    }

    fn finish(mut self) -> std::io::Result<(String, usize, usize)> {
        self.file.write_all(b"]\n")?;
        self.file.finish()?.flush()?;
        Ok((self.name, self.manifests, self.records))
    }
}

#[derive(Default)]
struct Rejections {
    by_reason: BTreeMap<String, usize>,
}

impl Rejections {
    fn note(&mut self, kind: &str, error: impl std::fmt::Display) {
        *self
            .by_reason
            .entry(format!("{kind}: {error}"))
            .or_default() += 1;
    }
}

/// Parse with the adapter, validate against the shared store as the
/// application will, and only then write the batch into the bundle.
fn export(
    store: &mut KnowledgeStore,
    bundle: &mut Bundle,
    adapter: &impl IngestionAdapter,
    text: &str,
    kind: &str,
    rejections: &mut Rejections,
) -> Result<(), Box<dyn std::error::Error>> {
    let batch = match adapter.parse(text) {
        Ok(batch) => batch,
        Err(error) => {
            rejections.note(kind, error);
            return Ok(());
        }
    };
    // A batch with nothing in it — a Russian help document whose screens
    // no car selects (`ADR-0034`) — is not a rejection and not a manifest.
    if batch.records.is_empty() {
        return Ok(());
    }
    match store.ingest_batch(adapter.parser_id(), adapter.parser_version(), batch.clone()) {
        Ok(_) => bundle.push(&batch),
        Err(error) => {
            rejections.note(kind, error);
            Ok(())
        }
    }
}

/// SDD's service procedures, whole and in words (`ADR-0051`): of every
/// programme-year its menu's items, told by the run profile beside it and by
/// the screens they show. What is not told is printed by its name with the
/// reason, so that a new sentence is seen and not lost.
#[allow(clippy::too_many_arguments)]
fn export_procedures<'a>(
    words: &Path,
    out: &Path,
    corpus: &Corpus,
    folders: impl Iterator<Item = &'a Path>,
    pairing: &Pairing,
    timeline: &ModelYearTimeline,
    store: &mut KnowledgeStore,
    rejections: &mut Rejections,
) -> Result<(String, usize, usize), Box<dyn std::error::Error>> {
    let mut texts = TextLookup::new();
    for item in std::fs::read_dir(words.join("texts"))? {
        texts.insert_from_xml(&std::fs::read_to_string(item?.path())?)?;
    }
    let texts = Arc::new(texts);
    let words: ProcedureWords =
        serde_json::from_str(&std::fs::read_to_string(words.join("words.json"))?)?;
    let words = Arc::new(words);
    let mut screens = ScreenLookup::default();
    for found in &corpus.screens {
        let name = found.path.file_name().and_then(|value| value.to_str());
        screens.insert_from_xml(name.unwrap_or_default(), &read(found)?)?;
    }
    if screens.is_empty() {
        return Err("the screens of SDD's procedures are not among the folders given".into());
    }
    let screens = Arc::new(screens);

    let mut bundle = Bundle::create(out, "procedures.json")?;
    let mut left_out: BTreeMap<LeftOut, usize> = BTreeMap::new();
    for directory in folders {
        let folder = directory.file_name().and_then(|value| value.to_str());
        let folder = folder.unwrap_or_default();
        let (Some(profile), Some(menu), Some((program, marker))) = (
            pairing.document(directory, "MDX_PROFILE"),
            pairing.menu(directory, &corpus.menus),
            pairing.car(folder),
        ) else {
            continue;
        };
        let Some(found) = corpus.menus.iter().find(|found| found.path == menu) else {
            continue;
        };
        let text = read(found)?;
        let mut source = source(found, &text)?;
        source.id = SourceId::new(format!("sdd-169-{}-procedures", slug(folder)))?;
        source.title = format!("{} ({folder})", source.title);
        let adapter = ServiceProcedureAdapter::new(
            source,
            program,
            marker,
            std::fs::read_to_string(&profile)?,
        )?
        .with_model_year_timeline(timeline.clone())
        .with_screens(screens.clone())
        .with_texts(texts.clone())
        .with_words(words.clone());
        for item in adapter.procedures(&text)?.1 {
            *left_out.entry(item).or_default() += 1;
        }
        export(
            store,
            &mut bundle,
            &adapter,
            &text,
            "service procedures",
            rejections,
        )?;
    }
    println!("  service procedures left out, by programme-years:");
    for (item, years) in left_out {
        println!("    {years:>3}  \"{}\": {}", item.name, item.reason);
    }
    Ok(bundle.finish()?)
}

/// From a complaint to what SDD would look at first (`ADR-0053`): its rules
/// of diagnosis, each programme's as one source, and the list of complaints
/// they begin from.
///
/// `folder` holds the rules by the paths the model-years' files call them by
/// (`rules`), those files in English and Russian under one name (`EN`, `RU`)
/// with the list of complaints beside them, and the reviewed words.
fn export_diagnosis(
    folder: &Path,
    out: &Path,
    pairing: &Pairing,
    timeline: &ModelYearTimeline,
    store: &mut KnowledgeStore,
    rejections: &mut Rejections,
) -> Result<(String, usize, usize), Box<dyn std::error::Error>> {
    const LISTS: &str = "/Common/Expressions/";
    const COMPLAINTS: &str = "SymptomList.xml";
    let words: DiagnosisWords = match std::fs::read_to_string(folder.join("words.json")) {
        Ok(text) => serde_json::from_str(&text)?,
        Err(_) => DiagnosisWords::default(),
    };
    let words = Arc::new(words);
    let mut shelf = RuleShelf::default();
    let rules = folder.join("rules");
    let mut waiting = vec![rules.clone()];
    while let Some(directory) = waiting.pop() {
        for item in std::fs::read_dir(directory)? {
            let path = item?.path();
            if path.is_dir() {
                waiting.push(path);
                continue;
            }
            let text = std::fs::read_to_string(&path)?;
            let name = path.strip_prefix(&rules)?.to_string_lossy();
            let name = format!("/{}", name.replace('\\', "/"));
            match name
                .strip_prefix(LISTS)
                .and_then(|rest| rest.split_once('/'))
            {
                Some((year, _)) => shelf.insert_lists(year, &text)?,
                None => shelf.insert_map(&name, &text)?,
            }
        }
    }
    let both = |name: &str| -> std::io::Result<(String, String)> {
        Ok((
            std::fs::read_to_string(folder.join("EN").join(name))?,
            std::fs::read_to_string(folder.join("RU").join(name))?,
        ))
    };
    let (english, russian) = both(COMPLAINTS)?;
    shelf.insert_complaints(&english)?;
    let shelf = Arc::new(shelf);

    let mut names: Vec<String> = std::fs::read_dir(folder.join("EN"))?
        .filter_map(|item| item.ok()?.file_name().into_string().ok())
        .filter(|name| name != COMPLAINTS)
        .collect();
    names.sort();
    let mut programmes: BTreeMap<String, (Vec<DiagnosisYear>, Vec<u8>)> = BTreeMap::new();
    for name in names {
        let (english, russian) = both(&name)?;
        let year = DiagnosisYear::read(&english)?;
        if year.maps().is_empty() {
            println!(
                "    {} {}: no diagnosis of its own",
                year.program, year.marker
            );
            continue;
        }
        let engines = pairing.variants_of(&year.program, &year.marker);
        let (years, bytes) = programmes.entry(year.program.clone()).or_default();
        years.push(year.with_russian(&russian)?.with_engines(engines));
        bytes.extend(english.into_bytes());
    }

    let mut bundle = Bundle::create(out, "diagnosis.json")?;
    let mut push = |batch: IngestionBatch, rejections: &mut Rejections| match store.ingest_batch(
        DIAGNOSIS_PARSER_ID,
        DIAGNOSIS_PARSER_VERSION,
        batch.clone(),
    ) {
        Ok(_) => bundle.push(&batch),
        Err(error) => {
            rejections.note("diagnosis", error);
            Ok(())
        }
    };
    let source = source_record(
        "sdd-169-complaints".into(),
        "SDD list of complaints".into(),
        COMPLAINTS.into(),
        english.as_bytes(),
    )?;
    let list = ComplaintListAdapter::new(source, words.clone())?;
    push(list.batch(&english, &russian)?, rejections)?;

    let mut left_out = DiagnosisLeftOut::default();
    for (program, (years, bytes)) in programmes {
        let markers: Vec<&str> = years.iter().map(|year| year.marker.as_str()).collect();
        let source = source_record(
            format!("sdd-169-{}-diagnosis", slug(&program)),
            format!("SDD rules of diagnosis ({program})"),
            format!("{program} {}", markers.join(", ")),
            &bytes,
        )?;
        let adapter = DiagnosticAdviceAdapter::new(
            source,
            years,
            timeline.clone(),
            shelf.clone(),
            words.clone(),
        )?;
        let (batch, left) = adapter.batch()?;
        push(batch, rejections)?;
        for (reason, count) in left.rules {
            *left_out.rules.entry(reason).or_default() += count;
        }
        for (name, (kinds, russian)) in left.names {
            let stands = left_out.names.entry(name).or_default();
            stands.0.extend(kinds);
            if stands.1.is_empty() {
                stands.1 = russian;
            }
        }
    }
    println!("  rules of diagnosis left out, by model-years:");
    for (reason, count) in &left_out.rules {
        println!("    {count:>7}  {reason}");
    }
    let unwritten = folder.join("names-to-write.json");
    println!(
        "  names of advice with no reviewed words: {}",
        left_out.names.len()
    );
    std::fs::write(unwritten, serde_json::to_string_pretty(&left_out.names)?)?;
    Ok(bundle.finish()?)
}

/// The reviewed names of the codes in Ukrainian (`ADR-0034`, amended
/// 2027-01-01), by their English.
fn names_in_ukrainian(folder: &Path) -> Result<NamesInWords, Box<dyn std::error::Error>> {
    #[derive(serde::Deserialize)]
    struct Words {
        rows: BTreeMap<String, String>,
    }
    let words: Words = serde_json::from_str(&std::fs::read_to_string(folder.join("words.json"))?)?;
    Ok(words.rows.into())
}

/// What may be wrong where a module keeps a code (`ADR-0054`): the causes of
/// SDD's help on codes, by the cars and the modules they are for, with the
/// reviewed words of `folder`.
fn export_fault_causes(
    folder: &Path,
    out: &Path,
    corpus: &Corpus,
    timeline: &ModelYearTimeline,
    cars: &CarList,
    store: &mut KnowledgeStore,
) -> Result<(String, usize, usize), Box<dyn std::error::Error>> {
    let words: CauseWords =
        serde_json::from_str(&std::fs::read_to_string(folder.join("words.json"))?)?;
    let name_of = |found: &Found| found.path.file_name().map(|name| name.to_ascii_lowercase());
    let russian: BTreeMap<_, &Found> = corpus
        .dtc_help_rus
        .iter()
        .map(|found| (name_of(found), found))
        .collect();
    let mut shelf = CauseShelf::new(timeline.clone(), cars.clone());
    // The source is all of the documents: its fingerprint is that of theirs.
    let mut prints = String::new();
    for found in &corpus.dtc_help {
        let ours = read(found)?;
        let theirs = match russian.get(&name_of(found)) {
            Some(found) => Some(read(found)?),
            None => None,
        };
        shelf.insert(&ours, theirs.as_deref())?;
        for text in [Some(ours), theirs].into_iter().flatten() {
            prints += &sha256_bytes(text.as_bytes());
        }
    }
    let source = source_record(
        "sdd-169-fault-causes".into(),
        "SDD possible causes of fault codes".into(),
        format!("{} documents of help on codes", corpus.dtc_help.len()),
        prints.as_bytes(),
    )?;
    let (batch, unwritten) = shelf.batch(&source, &words)?;
    println!("  causes with no reviewed words: {}", unwritten.len());
    std::fs::write(
        folder.join("rows-to-write.json"),
        serde_json::to_string_pretty(&unwritten)?,
    )?;
    let mut bundle = Bundle::create(out, "fault_causes.json")?;
    store.ingest_batch(
        FAULT_CAUSES_PARSER_ID,
        FAULT_CAUSES_PARSER_VERSION,
        batch.clone(),
    )?;
    bundle.push(&batch)?;
    Ok(bundle.finish()?)
}

/// What SDD draws live out of the modules of each programme, and what of it
/// goes with each of their codes (`ADR-0061`).
fn export_live_lists(
    folder: &Path,
    out: &Path,
    [scales, russian]: [&ConverterCatalogue; 2],
    store: &mut KnowledgeStore,
) -> Result<(String, usize, usize), Box<dyn std::error::Error>> {
    let words: LiveWords =
        serde_json::from_str(&std::fs::read_to_string(folder.join("words.json"))?)?;
    let mut files: Vec<_> = std::fs::read_dir(folder.join("lists"))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()?;
    files.sort();
    let lists: Vec<String> = files
        .iter()
        .map(std::fs::read_to_string)
        .collect::<Result<_, _>>()?;
    let adapter = LiveListAdapter {
        scales,
        russian,
        words: &words,
        kin: &LiveKin::of(lists.iter().map(String::as_str))?,
    };
    let mut left_out = LiveLeftOut::default();
    let mut bundle = Bundle::create(out, "live_list.json")?;
    for (file, gathered) in files.iter().zip(&lists) {
        let program = file.file_stem().and_then(|name| name.to_str());
        let program = program.ok_or("a list with no name")?;
        let source = source_record(
            format!("sdd-169-{}-live-list", slug(program)),
            format!("SDD list of what is drawn live ({program})"),
            "the list, and the lists of the fault codes".into(),
            gathered.as_bytes(),
        )?;
        let batch = adapter.batch(&source, gathered, &mut left_out)?;
        store.ingest_batch(LIVE_LIST_PARSER_ID, LIVE_LIST_PARSER_VERSION, batch.clone())?;
        bundle.push(&batch)?;
    }
    println!(
        "  drawn live and left out: {} numbers, {} codes with nothing else; scales that say nothing: {:?}",
        left_out.numbers, left_out.lists, left_out.scales
    );
    println!(
        "  drawn live with no reviewed words: {} names, {} states",
        left_out.names.len(),
        left_out.states.len()
    );
    for (name, unwritten) in [
        ("names-to-write.json", &left_out.names),
        ("states-to-write.json", &left_out.states),
    ] {
        std::fs::write(folder.join(name), serde_json::to_string_pretty(unwritten)?)?;
    }
    Ok(bundle.finish()?)
}

/// SDD's check of the stop-start system (`ADR-0055`): its two tables and the
/// reviewed words, all three in `folder`.
fn export_stop_start(
    folder: &Path,
    out: &Path,
    store: &mut KnowledgeStore,
) -> Result<(String, usize, usize), Box<dyn std::error::Error>> {
    let read = |name: &str| std::fs::read_to_string(folder.join(name));
    let parameters = read("SA_StopStartParameters.xml")?;
    let cars = read("SA_StopStartVehicleConfiguration.xml")?;
    let words: StopStartWords = serde_json::from_str(&read("words.json")?)?;
    let prints = sha256_bytes(parameters.as_bytes()) + &sha256_bytes(cars.as_bytes());
    let source = source_record(
        "sdd-169-stop-start".into(),
        "SDD check of the stop-start system".into(),
        "its two tables".into(),
        prints.as_bytes(),
    )?;
    let (batch, left_out) = StopStartAdapter::new(source)?.batch(&parameters, &cars, &words)?;
    println!(
        "  stop-start: named and not described: {:?}",
        left_out.not_described
    );
    println!(
        "  stop-start: with no reviewed words: {:?}",
        left_out.no_words
    );
    println!("  stop-start: cars with no list: {:?}", left_out.no_list);
    println!(
        "  stop-start: cars answered for before: {:?}",
        left_out.answered_before
    );
    let mut bundle = Bundle::create(out, "stop_start.json")?;
    store.ingest_batch(
        STOP_START_PARSER_ID,
        STOP_START_PARSER_VERSION,
        batch.clone(),
    )?;
    bundle.push(&batch)?;
    Ok(bundle.finish()?)
}

/// SDD's menus, and which car each is of.
struct Menus<'a> {
    corpus: &'a Corpus,
    folders: Vec<&'a Path>,
    pairing: &'a Pairing,
}

impl Menus<'_> {
    /// The menu of every model-year there is one for, with the fingerprints of
    /// what they were read from.
    fn each(
        &self,
        mut take: impl FnMut(&str, &str, &str) -> Result<(), KnowledgeError>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let mut prints = String::new();
        for directory in &self.folders {
            let folder = directory.file_name().and_then(|value| value.to_str());
            let (Some(menu), Some((program, marker))) = (
                self.pairing.menu(directory, &self.corpus.menus),
                self.pairing.car(folder.unwrap_or_default()),
            ) else {
                continue;
            };
            let menu = std::fs::read_to_string(menu)?;
            prints += &sha256_bytes(menu.as_bytes());
            take(&menu, &program, &marker)?;
        }
        Ok(prints)
    }
}

/// One of SDD's checks that its menus start: where its bundle goes, what its
/// source is called, and what reads it.
struct OfMenus {
    file: &'static str,
    source: [&'static str; 3],
    parser: (&'static str, &'static str),
}

/// SDD's checks of what an automatic gearbox has learned, of an older one's wear
/// and of whether every gear engages (`ADR-0057`), of the mixture an engine burns (`ADR-0058`) and of
/// the fluid a diesel's exhaust is cleaned with (`ADR-0059`); what the airbags' module
/// remembers of a crash (`ADR-0060`); and what set the alarm off (`ADR-0065`).
const GEARBOX: OfMenus = OfMenus {
    file: "gearbox.json",
    source: [
        "sdd-169-gearbox",
        "SDD check of what the gearbox has learned",
        "its program and the menus that start it",
    ],
    parser: (GEARBOX_PARSER_ID, GEARBOX_PARSER_VERSION),
};
const GEARBOX_WEAR: OfMenus = OfMenus {
    file: "gearbox_wear.json",
    source: [
        "sdd-169-gearbox-wear",
        "SDD check of an older gearbox for wear",
        "its programs and the menus that start them",
    ],
    parser: (GEARBOX_WEAR_PARSER_ID, GEARBOX_WEAR_PARSER_VERSION),
};
const GEARS: OfMenus = OfMenus {
    file: "gearbox_gears.json",
    source: [
        "sdd-169-gearbox-gears",
        "SDD check of whether every gear engages and holds",
        "its program and the menus that start it",
    ],
    parser: (GEARS_PARSER_ID, GEARS_PARSER_VERSION),
};
const FUEL_TRIMS: OfMenus = OfMenus {
    file: "fuel_trim.json",
    source: [
        "sdd-169-fuel-trim",
        "SDD check of the mixture an engine burns",
        "its programs and the menus that start them",
    ],
    parser: (FUEL_TRIM_PARSER_ID, FUEL_TRIM_PARSER_VERSION),
};
const ADBLUE: OfMenus = OfMenus {
    file: "adblue.json",
    source: [
        "sdd-169-adblue",
        "SDD checks of the exhaust fluid",
        "its programs, its table of the tanks and the menus that start them",
    ],
    parser: (ADBLUE_PARSER_ID, ADBLUE_PARSER_VERSION),
};
const CRASH_RECORD: OfMenus = OfMenus {
    file: "crash_record.json",
    source: [
        "sdd-169-crash-record",
        "SDD reading of what the airbags' module remembers of a crash",
        "its descriptions of the record and the menus that read it",
    ],
    parser: (CRASH_RECORD_PARSER_ID, CRASH_RECORD_PARSER_VERSION),
};
const ALARM_MEMORY: OfMenus = OfMenus {
    file: "alarm_memory.json",
    source: [
        "sdd-169-alarm-memory",
        "SDD reading of what set the alarm off",
        "its descriptions of the memory and the menus that read it",
    ],
    parser: (ALARM_MEMORY_PARSER_ID, ALARM_MEMORY_PARSER_VERSION),
};
const TIMING_CHAIN: OfMenus = OfMenus {
    file: "timing_chain.json",
    source: [
        "sdd-169-timing-chain",
        "SDD check of the timing chain",
        "its program, its table of the software it knows and the menus that start it",
    ],
    parser: (TIMING_CHAIN_PARSER_ID, TIMING_CHAIN_PARSER_VERSION),
};
const TERRAIN_MODES: OfMenus = OfMenus {
    file: "terrain_modes.json",
    source: [
        "sdd-169-terrain-modes",
        "SDD reading of the modes for rough ground",
        "its program and the menus that start it",
    ],
    parser: (TERRAIN_MODES_PARSER_ID, TERRAIN_MODES_PARSER_VERSION),
};

/// What `check.json` of the mixture's check holds.
#[derive(serde::Deserialize)]
struct FuelTrimWritten {
    parts: FuelTrimParts,
    memories: Vec<FuelTrimMemory>,
}

/// And that of the checks of the exhaust fluid.
#[derive(serde::Deserialize)]
struct AdBlueWritten {
    parts: AdBlueParts,
    excepted: Vec<AdBlueExcepted>,
}

/// And that of the record of a crash.
#[derive(serde::Deserialize)]
struct CrashRecordWritten {
    parts: CrashRecordParts,
    cars: Vec<CrashRecordKind>,
}

/// And that of the alarm's memory.
#[derive(serde::Deserialize)]
struct AlarmMemoryWritten {
    parts: AlarmMemoryParts,
    asked: Vec<AlarmMemoryAsked>,
}

/// And that of the modes for rough ground.
#[derive(serde::Deserialize)]
struct TerrainModesWritten {
    parts: TerrainModesParts,
    excepted: Vec<TerrainModesExcepted>,
}

/// One such check as its shelf has it, with the cars whose menus have it.
/// `prints` are the fingerprints of what it goes by and of all the menus.
fn export_of_menus(
    of: &OfMenus,
    prints: &str,
    batch: impl Fn(&SourceRecord) -> Result<IngestionBatch, KnowledgeError>,
    out: &Path,
    store: &mut KnowledgeStore,
) -> Result<(String, usize, usize), Box<dyn std::error::Error>> {
    let [id, title, what] = of.source.map(String::from);
    let batch = batch(&source_record(id, title, what, prints.as_bytes())?)?;
    let mut bundle = Bundle::create(out, of.file)?;
    store.ingest_batch(of.parser.0, of.parser.1, batch.clone())?;
    bundle.push(&batch)?;
    Ok(bundle.finish()?)
}

/// A DID record's id without its source — `did.<keyed>.p<n>` — the part both
/// language packs build identically (`ADR-0034`, amended 2026-10-03).
fn record_tail(id: &str) -> Option<&str> {
    id.find(".did.").map(|at| &id[at + 1..])
}

/// One `key=value` field of an encoding descriptor, the catalogue export's
/// four escapes reversed.
fn descriptor_field(text: &str, key: &str) -> Option<String> {
    text.split(';').find_map(|part| {
        let (name, value) = part.split_once('=')?;
        (name.trim() == key).then(|| {
            value
                .trim()
                .replace("%3D", "=")
                .replace("%7C", "|")
                .replace("%3B", ";")
                .replace("%25", "%")
        })
    })
}

fn read(found: &Found) -> std::io::Result<String> {
    std::fs::read_to_string(&found.path)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const USAGE: &str =
        "usage: export_manifests [--procedures <folder>] [--diagnosis <folder>] [--causes <folder>] [--stop-start <folder>] [--gearbox <folder>] [--fuel-trims <folder>] [--adblue <folder>] [--crash-record <folder>] [--alarm-memory <folder>] [--timing-chain <folder>] [--terrain-modes <folder>] [--live-lists <folder>] [--code-names <folder>] <out dir> <root>...";
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut procedures, mut diagnosis, mut causes) = (None, None, None);
    let (mut stop_start, mut gearbox, mut fuel_trims) = (None, None, None);
    let (mut adblue, mut crash_record, mut live_lists) = (None, None, None);
    let (mut alarm_memory, mut timing_chain, mut terrain_modes) = (None, None, None);
    let mut code_names = None;
    let mut args = &args[..];
    while let [option, folder, rest @ ..] = args {
        match option.as_str() {
            "--procedures" => procedures = Some(Path::new(folder)),
            "--diagnosis" => diagnosis = Some(Path::new(folder)),
            "--causes" => causes = Some(Path::new(folder)),
            "--stop-start" => stop_start = Some(Path::new(folder)),
            "--gearbox" => gearbox = Some(Path::new(folder)),
            "--fuel-trims" => fuel_trims = Some(Path::new(folder)),
            "--adblue" => adblue = Some(Path::new(folder)),
            "--crash-record" => crash_record = Some(Path::new(folder)),
            "--alarm-memory" => alarm_memory = Some(Path::new(folder)),
            "--timing-chain" => timing_chain = Some(Path::new(folder)),
            "--terrain-modes" => terrain_modes = Some(Path::new(folder)),
            "--live-lists" => live_lists = Some(Path::new(folder)),
            "--code-names" => code_names = Some(Path::new(folder)),
            _ => break,
        }
        args = rest;
    }
    let [out, roots @ ..] = args else {
        return Err(USAGE.into());
    };
    if roots.is_empty() {
        return Err(USAGE.into());
    }
    let out = Path::new(out);
    std::fs::create_dir_all(out)?;

    let mut corpus = Corpus::default();
    for root in roots {
        let root = Path::new(root);
        walk(root, root, &mut corpus)?;
    }
    println!(
        "found: {} platform, {} module index, {} converter, {} converter (rus), {} DID snapshot, {} DID snapshot (rus), {} DTC help, {} DTC help (rus), {} DTC index, {} DTC index (rus), {} ODST, {} ODST (rus), {} IVS, {} link monitor, {} VIN decode, {} module text, {} CCF, {} screens, {} other text items",
        corpus.platforms.len(),
        corpus.mdx.len(),
        corpus.converters.len(),
        corpus.converters_rus.len(),
        corpus.snapshots.len(),
        corpus.snapshots_rus.len(),
        corpus.dtc_help.len(),
        corpus.dtc_help_rus.len(),
        corpus.dtc_index.len(),
        corpus.dtc_index_rus.len(),
        corpus.odst.len(),
        corpus.odst_rus.len(),
        corpus.ivs.len(),
        corpus.link_monitor.len(),
        corpus.vin.len(),
        corpus.module_text.len(),
        corpus.ccf.len(),
        corpus.screens.len(),
        corpus.texts.len()
    );

    let mut converters = ConverterCatalogue::new();
    for found in &corpus.converters {
        let _ = converters.insert_from_xml(&read(found)?);
    }
    // The same converters from the Russian pack: the same ids and ranges,
    // the states named in Russian (`ADR-0034`, amended 2026-10-03).
    let mut converters_rus = ConverterCatalogue::new();
    for found in &corpus.converters_rus {
        let _ = converters_rus.insert_from_xml(&read(found)?);
    }

    // Pass one: observe every breakpoint marker the platform and DID
    // documents declare, without deriving anything yet.
    let mut timeline = ModelYearTimeline::new();
    let mut observe = |batch: &IngestionBatch| -> Result<(), KnowledgeError> {
        for record in &batch.records {
            let program = match &record.applicability.vehicle_program {
                DimensionConstraint::OneOf { values } if values.len() == 1 => &values[0],
                _ => continue,
            };
            if let Some(DimensionConstraint::OneOf { values }) =
                record.applicability.other.get(YEAR_BREAKPOINT_DIMENSION)
            {
                for marker in values {
                    timeline.observe(program, marker)?;
                }
            }
        }
        Ok(())
    };
    for found in &corpus.platforms {
        let text = read(found)?;
        if let Ok(batch) = PlatformAdapter::new(source(found, &text)?)?.parse(&text) {
            observe(&batch)?;
        }
    }
    // The same pass collects how SDD's DID formatting document describes the
    // bytes of the battery identifiers (ADR-0030). That document names no
    // module, so its rows reach nothing on their own; joined to the platform
    // document, which names the module, they make a readable parameter.
    let mut battery_formatting = BatteryFormatting::new();
    // Which kept row each catalogue record became, by the record id's tail
    // — the part both language packs build identically — and which files
    // held them, so that the Russian pack's names find their rows by
    // structure (`ADR-0034`, amended 2026-10-03) and only its twins of
    // those files are read for it.
    let mut battery_rows: BTreeMap<String, (u16, usize)> = BTreeMap::new();
    let mut battery_files: BTreeSet<std::ffi::OsString> = BTreeSet::new();
    // And the programme-years whose cluster's odometer the catalogue names
    // itself (ADR-0024, amended 2026-12-19): the module's own index gives it
    // for the rest.
    let mut odometers: BTreeSet<(String, String)> = BTreeSet::new();
    for found in &corpus.snapshots {
        let text = read(found)?;
        if let Ok(batch) =
            DidFormattingAdapter::new(source(found, &text)?, converters.clone())?.parse(&text)
        {
            for record in &batch.records {
                let (
                    knowledge::ClaimKey::ParameterDefinition { parameter },
                    knowledge::KnowledgeValue::IdentifierDefinition {
                        identifier,
                        encoding,
                        unit,
                    },
                ) = (&record.key, &record.value)
                else {
                    continue;
                };
                let Some(number) = identifier
                    .strip_prefix("0x")
                    .or_else(|| identifier.strip_prefix("0X"))
                    .and_then(|digits| u16::from_str_radix(digits, 16).ok())
                else {
                    continue;
                };
                if number == CLUSTER_ODOMETER {
                    odometers.extend(programme_years(&record.applicability));
                }
                let Some(index) = battery_formatting.insert(
                    number,
                    parameter,
                    encoding.as_deref(),
                    unit.as_deref(),
                ) else {
                    continue;
                };
                if let Some(tail) = record_tail(&record.id) {
                    battery_rows.insert(tail.to_string(), (number, index));
                }
                if let Some(name) = found.path.file_name() {
                    battery_files.insert(name.to_os_string());
                }
            }
            observe(&batch)?;
        }
    }
    for found in &corpus.snapshots_rus {
        if !found
            .path
            .file_name()
            .is_some_and(|name| battery_files.contains(name))
        {
            continue;
        }
        let text = read(found)?;
        let adapter = DidFormattingAdapter::new(
            source_in(found, &text, Some(DTC_HELP_LANGUAGE_RUSSIAN))?,
            converters_rus.clone(),
        )?
        .with_language(DTC_HELP_LANGUAGE_RUSSIAN)?;
        let Ok(batch) = adapter.parse(&text) else {
            continue;
        };
        let namespace = format!("{PARAMETER_TEXT_NAMESPACE}.{DTC_HELP_LANGUAGE_RUSSIAN}");
        for record in &batch.records {
            let (
                knowledge::ClaimKey::IdentifierDefinition {
                    namespace: written_under,
                },
                knowledge::KnowledgeValue::IdentifierDefinition {
                    encoding: Some(encoding),
                    ..
                },
            ) = (&record.key, &record.value)
            else {
                continue;
            };
            if written_under != &namespace {
                continue;
            }
            let Some(&(identifier, index)) =
                record_tail(&record.id).and_then(|tail| battery_rows.get(tail))
            else {
                continue;
            };
            if let Some(name) = descriptor_field(encoding, "name") {
                battery_formatting.insert_text(identifier, index, DTC_HELP_LANGUAGE_RUSSIAN, &name);
            }
        }
    }
    let battery_formatting = std::sync::Arc::new(battery_formatting);
    // And what each module's own index says of its identifiers' bytes
    // (ADR-0030, amended 2026-12-15), filed by the directory's car and the
    // file name's module, as the index itself is below.
    let pairing = match &corpus.vehicle_manifest {
        Some(found) => Pairing::read(&read(found)?)
            .map_err(|error| format!("the list of documents per car: {error}"))?,
        None => Pairing::default(),
    };
    let cars = Arc::new(match &corpus.vehicle_manifest {
        Some(found) => CarList::read(&read(found)?)?,
        None => CarList::default(),
    });
    let mut module_layouts = ModuleLayouts::new();
    let mut laid_out = 0usize;
    for found in &corpus.mdx {
        let (Some((program, marker)), Some(module)) =
            (mdx_qualification(found, &pairing), file_module(found))
        else {
            continue;
        };
        laid_out += module_layouts
            .read(&program, &marker, &module, &read(found)?)
            .unwrap_or(0);
    }
    println!("module indexes: {laid_out} identifiers with a layout of their own");
    println!(
        "the cluster's odometer: the catalogue names it on {} programme-years; the module indexes give it for the rest",
        odometers.len()
    );
    let module_layouts = std::sync::Arc::new(module_layouts);
    println!(
        "battery: {} identifiers described byte by byte, {} rows named in {}",
        battery_formatting.identifiers(),
        battery_formatting.named_in(DTC_HELP_LANGUAGE_RUSSIAN),
        DTC_HELP_LANGUAGE_RUSSIAN
    );
    println!(
        "timeline: {} programmes with a breakpoint sequence",
        timeline.programs().count()
    );

    // Pass two: ingest everything into one store, deriving year ranges, and
    // write what the store accepted. The built-in manifests go in first: the
    // derived normal-fixed identifiers (ADR-0017) cite their evidence.
    let mut store = KnowledgeStore::new();
    for (name, text) in BUILT_IN_MANIFESTS {
        store
            .ingest(&JsonManifestAdapter, text)
            .map_err(|error| format!("built-in manifest {name}: {error}"))?;
    }
    let mut rejections = Rejections::default();
    let mut summary = Vec::new();

    let mut bundle = Bundle::create(out, "platform.json")?;
    // SDD's module list per programme-year, for the module documents whose
    // header names another module than their file (below).
    let mut platform_modules: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    for found in &corpus.platforms {
        let text = read(found)?;
        let adapter = PlatformAdapter::new(source(found, &text)?)?
            .with_timeline(timeline.clone())
            .with_derived_normal_fixed_identifiers()
            .with_derived_eleven_bit_identifiers()
            .with_battery_formatting(battery_formatting.clone())
            .with_module_layouts(module_layouts.clone());
        if let Ok(batch) = adapter.parse(&text) {
            for record in &batch.records {
                if record.entity.kind != knowledge::EntityKind::EcuFamily {
                    continue;
                }
                let one = |constraint: Option<&DimensionConstraint>| match constraint {
                    Some(DimensionConstraint::OneOf { values }) if values.len() == 1 => {
                        Some(values[0].clone())
                    }
                    _ => None,
                };
                if let (Some(program), Some(marker)) = (
                    one(Some(&record.applicability.vehicle_program)),
                    one(record.applicability.other.get(YEAR_BREAKPOINT_DIMENSION)),
                ) {
                    platform_modules
                        .entry((program, marker))
                        .or_default()
                        .insert(record.entity.id.clone());
                }
            }
        }
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "platform",
            &mut rejections,
        )?;
    }
    summary.push(bundle.finish()?);

    // What each module declares it will accept (ADR-0035): knowledge only,
    // and nothing in the product sends any of it.
    let mut bundle = Bundle::create(out, "module_access.json")?;
    let mut without_qualification = 0usize;
    let mut refiled = 0usize;
    let mut by_engine = 0usize;
    let mut engines_cache: BTreeMap<PathBuf, PcmEngines> = BTreeMap::new();
    // The documents of each folder and the engines the fuel-split ones serve,
    // for the run profiles below.
    let mut folders: BTreeMap<PathBuf, BTreeMap<String, BTreeSet<String>>> = BTreeMap::new();
    for found in &corpus.mdx {
        let Some((program, marker)) = mdx_qualification(found, &pairing) else {
            without_qualification += 1;
            continue;
        };
        let text = read(found)?;
        let stem = found
            .path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_string();
        let file_module = file_module(found).unwrap_or_default();
        let listed = platform_modules
            .get(&(program.clone(), marker.clone()))
            .is_some_and(|modules| modules.contains(&file_module));
        let header = header_module(&text);
        if listed
            && header
                .as_deref()
                .is_some_and(|header| header != file_module)
        {
            refiled += 1;
        }
        let catalogued = odometers.contains(&(program.clone(), marker.clone()));
        let mut adapter = ModuleAccessAdapter::new(mdx_source(found, &text)?, program, marker)?
            .with_model_year_timeline(timeline.clone())
            .with_file_module(file_module, listed);
        if catalogued {
            adapter = adapter.with_catalogued_odometer();
        }
        let directory = found
            .path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let documents = folders.entry(directory.clone()).or_default();
        if let Some(kind) = pcm_fuel(&stem) {
            let engines = engines_cache
                .entry(directory.clone())
                .or_insert_with(|| PcmEngines::read(&directory, &pairing, &corpus.menus));
            let served = engines.served(kind, &stem);
            if !served.is_empty() {
                by_engine += 1;
                adapter = adapter.with_powertrains(served.clone());
                documents.insert(stem.clone(), served);
            }
        }
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "module access",
            &mut rejections,
        )?;
    }
    if without_qualification > 0 {
        println!(
            "  {without_qualification} module indexes sat in a directory that names no programme-year and were skipped"
        );
    }
    println!(
        "  module indexes: {refiled} filed under the module of their file name, not their header; {by_engine} engine-controller documents narrowed to the engines they serve"
    );
    summary.push(bundle.finish()?);

    // How SDD runs each routine of a programme-year (ADR-0036, 2026-12-19):
    // the run profile its own list names for the folder, the engines of its
    // configuration menu and, where the menu names none, of the document that
    // defines the routine. One profile can serve several folders, so the
    // folder joins the source's identifier.
    let mut bundle = Bundle::create(out, "routine_runs.json")?;
    let mut without_profile = Vec::new();
    for (directory, documents) in &folders {
        let folder = directory
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        let Some(path) = pairing.document(directory, "MDX_PROFILE") else {
            without_profile.push(folder.to_string());
            continue;
        };
        let (Some(found), Some((program, marker))) = (
            corpus.run_profiles.iter().find(|found| found.path == path),
            pairing.car(folder),
        ) else {
            without_profile.push(folder.to_string());
            continue;
        };
        // Whether SDD offers a procedure is the menu's to say, and a
        // profile with no menu would say of every procedure that it is
        // offered nowhere. That is not a default to fall into: the export
        // stops and names the car.
        let Some(menu) = pairing.menu(directory, &corpus.menus) else {
            return Err(format!(
                "{folder} has a run profile and no menu among the folders given: \
                 what SDD offers on that car cannot be said"
            )
            .into());
        };
        let offers = ProcedureOffers::read(&std::fs::read_to_string(menu)?)?;
        let text = read(found)?;
        let mut source = source(found, &text)?;
        source.id = SourceId::new(format!("sdd-169-{}-runs", slug(folder)))?;
        source.title = format!(
            "SDD {folder} {}",
            path.file_stem()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
        );
        let adapter = RoutineProfileAdapter::new(source, program, marker)?
            .with_model_year_timeline(timeline.clone())
            .with_offers(offers)
            .with_definition_engines(documents.clone());
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "routine runs",
            &mut rejections,
        )?;
    }
    if !without_profile.is_empty() {
        println!(
            "  no run profile for {}: their routines stay declarations",
            without_profile.join(", ")
        );
    }
    // What SDD's list of cars states of each variant beside its engine: the
    // values its menus ask a car for that no configuration file holds
    // (ADR-0036, amendment of 2026-12-19, the second). Filed with the runs,
    // which are what is offered by them.
    if let Some(found) = &corpus.vehicle_manifest {
        let text = read(found)?;
        let adapter =
            VariantQualifiersAdapter::new(source(found, &text)?)?.with_timeline(timeline.clone());
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "variant qualifiers",
            &mut rejections,
        )?;
    }
    summary.push(bundle.finish()?);

    match procedures {
        Some(words) => summary.push(export_procedures(
            words,
            out,
            &corpus,
            folders.keys().map(PathBuf::as_path),
            &pairing,
            &timeline,
            &mut store,
            &mut rejections,
        )?),
        None => println!("  no reviewed words given: SDD's service procedures are not exported"),
    }
    match diagnosis {
        Some(folder) => summary.push(export_diagnosis(
            folder,
            out,
            &pairing,
            &timeline,
            &mut store,
            &mut rejections,
        )?),
        None => println!("  no rules of diagnosis given: SDD's advice is not exported"),
    }
    match causes {
        Some(folder) => summary.push(export_fault_causes(
            folder, out, &corpus, &timeline, &cars, &mut store,
        )?),
        None => println!("  no words of the causes given: they are not exported"),
    }
    match stop_start {
        Some(folder) => summary.push(export_stop_start(folder, out, &mut store)?),
        None => println!("  no tables of the stop-start check given: it is not exported"),
    }
    let menus = Menus {
        corpus: &corpus,
        folders: folders.keys().map(PathBuf::as_path).collect(),
        pairing: &pairing,
    };
    match gearbox {
        Some(folder) => {
            let written = std::fs::read_to_string(folder.join("check.json"))?;
            let mut shelf = GearboxShelf::new(serde_json::from_str(&written)?, timeline.clone())?;
            let prints = sha256_bytes(written.as_bytes())
                + &menus.each(|menu, program, marker| shelf.insert(menu, program, marker))?;
            let batch = |source: &SourceRecord| shelf.batch(source);
            summary.push(export_of_menus(&GEARBOX, &prints, batch, out, &mut store)?);

            let written = std::fs::read_to_string(folder.join("wear.json"))?;
            let kind = serde_json::from_str(&written)?;
            let mut shelf = GearboxWearShelf::new(kind, timeline.clone())?;
            let prints = sha256_bytes(written.as_bytes())
                + &menus.each(|menu, program, marker| shelf.insert(menu, program, marker))?;
            let batch = |source: &SourceRecord| shelf.batch(source);
            summary.push(export_of_menus(
                &GEARBOX_WEAR,
                &prints,
                batch,
                out,
                &mut store,
            )?);

            let written = std::fs::read_to_string(folder.join("gears.json"))?;
            let parts = serde_json::from_str(&written)?;
            let mut shelf = GearsShelf::new(parts, timeline.clone())?;
            let prints = sha256_bytes(written.as_bytes())
                + &menus.each(|menu, program, marker| shelf.insert(menu, program, marker))?;
            let batch = |source: &SourceRecord| shelf.batch(source);
            summary.push(export_of_menus(&GEARS, &prints, batch, out, &mut store)?);
        }
        None => println!("  no kinds of gearbox given: the checks of one are not exported"),
    }
    match fuel_trims {
        Some(folder) => {
            let written = std::fs::read_to_string(folder.join("check.json"))?;
            let FuelTrimWritten { parts, memories } = serde_json::from_str(&written)?;
            let mut shelf = FuelTrimShelf::new(parts, memories, timeline.clone())?;
            let prints = sha256_bytes(written.as_bytes())
                + &menus.each(|menu, program, marker| shelf.insert(menu, program, marker))?;
            let batch = |source: &SourceRecord| shelf.batch(source);
            summary.push(export_of_menus(
                &FUEL_TRIMS,
                &prints,
                batch,
                out,
                &mut store,
            )?);
        }
        None => println!("  no numbers of the mixture given: the check of it is not exported"),
    }
    match adblue {
        Some(folder) => {
            let written = std::fs::read_to_string(folder.join("check.json"))?;
            let table = std::fs::read_to_string(folder.join("tanks.xml"))?;
            let AdBlueWritten { parts, excepted } = serde_json::from_str(&written)?;
            let mut shelf = AdBlueShelf::new(parts, &table, excepted, timeline.clone())?;
            let prints = sha256_bytes(written.as_bytes())
                + &sha256_bytes(table.as_bytes())
                + &menus.each(|menu, program, marker| shelf.insert(menu, program, marker))?;
            let batch = |source: &SourceRecord| shelf.batch(source);
            summary.push(export_of_menus(&ADBLUE, &prints, batch, out, &mut store)?);
        }
        None => println!("  no numbers of the exhaust fluid given: its checks are not exported"),
    }
    match crash_record {
        Some(folder) => {
            let written = std::fs::read_to_string(folder.join("check.json"))?;
            let CrashRecordWritten { parts, cars } = serde_json::from_str(&written)?;
            let mut shelf = CrashRecordShelf::new(parts, cars, timeline.clone())?;
            let prints = sha256_bytes(written.as_bytes())
                + &menus.each(|menu, program, marker| shelf.insert(menu, program, marker))?;
            let batch = |source: &SourceRecord| shelf.batch(source);
            summary.push(export_of_menus(
                &CRASH_RECORD,
                &prints,
                batch,
                out,
                &mut store,
            )?);
        }
        None => println!("  no kinds of a crash's record given: it is not exported"),
    }
    match alarm_memory {
        Some(folder) => {
            let written = std::fs::read_to_string(folder.join("check.json"))?;
            let AlarmMemoryWritten { parts, asked } = serde_json::from_str(&written)?;
            let mut shelf = AlarmMemoryShelf::new(parts, asked, timeline.clone())?;
            let prints = sha256_bytes(written.as_bytes())
                + &menus.each(|menu, program, marker| shelf.insert(menu, program, marker))?;
            let batch = |source: &SourceRecord| shelf.batch(source);
            summary.push(export_of_menus(
                &ALARM_MEMORY,
                &prints,
                batch,
                out,
                &mut store,
            )?);
        }
        None => println!("  no ways of the alarm's memory given: it is not exported"),
    }
    match timing_chain {
        Some(folder) => {
            let written = std::fs::read_to_string(folder.join("check.json"))?;
            let table = std::fs::read_to_string(folder.join("software.xml"))?;
            let parts: TimingChainParts = serde_json::from_str(&written)?;
            let mut shelf = TimingChainShelf::new(parts, &table, timeline.clone())?;
            let prints = sha256_bytes(written.as_bytes())
                + &sha256_bytes(table.as_bytes())
                + &menus.each(|menu, program, marker| shelf.insert(menu, program, marker))?;
            let batch = |source: &SourceRecord| shelf.batch(source);
            summary.push(export_of_menus(
                &TIMING_CHAIN,
                &prints,
                batch,
                out,
                &mut store,
            )?);
        }
        None => println!("  no table of the timing chain given: its check is not exported"),
    }
    match terrain_modes {
        Some(folder) => {
            let written = std::fs::read_to_string(folder.join("check.json"))?;
            let TerrainModesWritten { parts, excepted } = serde_json::from_str(&written)?;
            let mut shelf = TerrainModesShelf::new(parts, excepted, timeline.clone())?;
            let prints = sha256_bytes(written.as_bytes())
                + &menus.each(|menu, program, marker| shelf.insert(menu, program, marker))?;
            let batch = |source: &SourceRecord| shelf.batch(source);
            summary.push(export_of_menus(
                &TERRAIN_MODES,
                &prints,
                batch,
                out,
                &mut store,
            )?);
        }
        None => println!("  no numbers of the modes for rough ground given: not exported"),
    }
    match live_lists {
        Some(folder) => summary.push(export_live_lists(
            folder,
            out,
            [&converters, &converters_rus],
            &mut store,
        )?),
        None => println!("  no lists of what is drawn live given: they are not exported"),
    }

    let mut bundle = Bundle::create(out, "did_catalogue.json")?;
    for found in &corpus.snapshots {
        let text = read(found)?;
        let adapter = DidFormattingAdapter::new(source(found, &text)?, converters.clone())?
            .with_timeline(timeline.clone());
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "did",
            &mut rejections,
        )?;
    }
    // The same catalogue in Russian (`ADR-0034`, amended 2026-10-03): the
    // names beside the English, joined by structure, and nothing else.
    for found in &corpus.snapshots_rus {
        let text = read(found)?;
        let adapter = DidFormattingAdapter::new(
            source_in(found, &text, Some(DTC_HELP_LANGUAGE_RUSSIAN))?,
            converters_rus.clone(),
        )?
        .with_timeline(timeline.clone())
        .with_language(DTC_HELP_LANGUAGE_RUSSIAN)?;
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "did-rus",
            &mut rejections,
        )?;
    }
    summary.push(bundle.finish()?);

    let mut bundle = Bundle::create(out, "dtc_index.json")?;
    for found in &corpus.dtc_index {
        let text = read(found)?;
        let name = found
            .path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("");
        if name == "dtcFaultTypes.xml" {
            let adapter = DtcFaultTypeAdapter::new(source(found, &text)?)?;
            export(
                &mut store,
                &mut bundle,
                &adapter,
                &text,
                "dtc-index",
                &mut rejections,
            )?;
        } else {
            let adapter = DtcDescriptionAdapter::new(source(found, &text)?)?;
            export(
                &mut store,
                &mut bundle,
                &adapter,
                &text,
                "dtc-index",
                &mut rejections,
            )?;
        }
    }
    // The same descriptions in Russian, from JLR's own pack (`ADR-0034`,
    // amended), as their own claim beside the English alias.
    for found in &corpus.dtc_index_rus {
        let text = read(found)?;
        let adapter =
            DtcDescriptionAdapter::new(source_in(found, &text, Some(DTC_HELP_LANGUAGE_RUSSIAN))?)?
                .with_language(DTC_HELP_LANGUAGE_RUSSIAN)?;
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "dtc-index-rus",
            &mut rejections,
        )?;
    }
    // And in Ukrainian, which SDD ships none in: the English names told in the
    // reviewed words of `--code-names`, here the index's, below the help's.
    let ukrainian = code_names.map(names_in_ukrainian).transpose()?;
    match &ukrainian {
        None => println!("  no words of the codes' names given: they stay in English"),
        Some(words) => {
            for found in &corpus.dtc_index {
                if found.path.ends_with("dtcFaultTypes.xml") {
                    continue;
                }
                let text = read(found)?;
                let adapter = DtcDescriptionAdapter::new(source_in(found, &text, Some("ukr"))?)?
                    .in_words("ukr", words.clone())?;
                export(
                    &mut store,
                    &mut bundle,
                    &adapter,
                    &text,
                    "dtc-index-ukr",
                    &mut rejections,
                )?;
            }
        }
    }
    summary.push(bundle.finish()?);

    let mut bundle = Bundle::create(out, "dtc_help.json")?;
    for found in &corpus.dtc_help {
        let text = read(found)?;
        let adapter = DtcHelpAdapter::new(source(found, &text)?)?
            .with_timeline(timeline.clone())
            .with_cars(cars.clone());
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "dtc-help",
            &mut rejections,
        )?;
    }
    // The same names and screens in Russian, from JLR's own pack (`ADR-0034`):
    // the words of each a car can be given, written beside the English.
    for found in &corpus.dtc_help_rus {
        let text = read(found)?;
        let adapter =
            DtcHelpAdapter::new(source_in(found, &text, Some(DTC_HELP_LANGUAGE_RUSSIAN))?)?
                .with_timeline(timeline.clone())
                .with_cars(cars.clone())
                .with_language(DTC_HELP_LANGUAGE_RUSSIAN)?;
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "dtc-help-rus",
            &mut rejections,
        )?;
    }
    if let Some(words) = &ukrainian {
        for found in &corpus.dtc_help {
            let text = read(found)?;
            let adapter = DtcHelpAdapter::new(source_in(found, &text, Some("ukr"))?)?
                .in_words("ukr", words.clone())?;
            export(
                &mut store,
                &mut bundle,
                &adapter,
                &text,
                "dtc-help-ukr",
                &mut rejections,
            )?;
        }
    }
    summary.push(bundle.finish()?);

    let mut bundle = Bundle::create(out, "odst.json")?;
    for found in &corpus.odst {
        let text = read(found)?;
        let adapter = OdstInfoAdapter::new(source(found, &text)?)?;
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "odst",
            &mut rejections,
        )?;
    }
    // The same screens in Russian, from JLR's own pack (`ADR-0034`).
    for found in &corpus.odst_rus {
        let text = read(found)?;
        let adapter =
            OdstInfoAdapter::new(source_in(found, &text, Some(DTC_HELP_LANGUAGE_RUSSIAN))?)?
                .with_language(DTC_HELP_LANGUAGE_RUSSIAN)?;
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "odst-rus",
            &mut rejections,
        )?;
    }
    summary.push(bundle.finish()?);

    // JLR's part lineage (ADR-0033). Only what SDD stamps as production
    // data is ingested: its own test documents are the ones carrying service
    // actions and coordinated flash lists, and they are skipped by name of
    // that stamp rather than by file name. Three of the production files are
    // byte-identical copies of one document, so the same content is ingested
    // once.
    let mut bundle = Bundle::create(out, "ivs_lineage.json")?;
    let mut skipped_ivs = 0usize;
    let mut seen_ivs: BTreeSet<String> = BTreeSet::new();
    for found in &corpus.ivs {
        let text = read(found)?;
        if !IvsLineageAdapter::is_production(&text) {
            skipped_ivs += 1;
            continue;
        }
        if !seen_ivs.insert(sha256_bytes(text.as_bytes())) {
            skipped_ivs += 1;
            continue;
        }
        let adapter = IvsLineageAdapter::new(source(found, &text)?)?;
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "ivs",
            &mut rejections,
        )?;
    }
    summary.push(bundle.finish()?);
    if skipped_ivs > 0 {
        println!(
            "IVS: {skipped_ivs} document(s) skipped — SDD's own test files and repeated copies (ADR-0033)"
        );
    }

    let mut bundle = Bundle::create(out, "can_link_monitor.json")?;
    for found in &corpus.link_monitor {
        let text = read(found)?;
        let adapter =
            CanLinkMonitorAdapter::new(source(found, &text)?)?.with_timeline(timeline.clone());
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "link-monitor",
            &mut rejections,
        )?;
    }
    summary.push(bundle.finish()?);

    let mut bundle = Bundle::create(out, "vin_decode.json")?;
    for found in &corpus.vin {
        let text = read(found)?;
        let adapter = VinDecodeAdapter::new(source(found, &text)?)?;
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "vin-decode",
            &mut rejections,
        )?;
    }
    summary.push(bundle.finish()?);

    let mut bundle = Bundle::create(out, "sdd_text.json")?;
    for found in &corpus.module_text {
        let text = read(found)?;
        let adapter = ModuleTextAdapter::new(source(found, &text)?)?;
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "module-text",
            &mut rejections,
        )?;
    }
    summary.push(bundle.finish()?);

    // The configuration descriptions (ADR-0028), their titles and options
    // resolved through the whole text database in English and Russian.
    let mut lookup = TextLookup::new();
    for found in corpus.texts.iter().chain(corpus.module_text.iter()) {
        if let Err(error) = lookup.insert_from_xml(&read(found)?) {
            rejections.note("text-item", error);
        }
    }
    let lookup = Arc::new(lookup);
    let mut bundle = Bundle::create(out, "ccf.json")?;
    for found in &corpus.ccf {
        let text = read(found)?;
        let adapter = CcfAdapter::new(source(found, &text)?)?
            .with_timeline(timeline.clone())
            .with_texts(lookup.clone());
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "ccf",
            &mut rejections,
        )?;
    }
    summary.push(bundle.finish()?);

    // Which optional module a car carries, as SDD qualifies it: the
    // definitions it selects a module's by, and the configure-module
    // procedures it offers under a qualifier. A menu with no configuration
    // description beside it has no programme-year to stand under and is
    // left out; so is every car without one.
    let mut bundle = Bundle::create(out, "module_presence.json")?;
    for found in &corpus.module_definitions {
        let text = read(found)?;
        let adapter = ModuleDefinitionAdapter::new(mdx_source(found, &text)?)?
            .with_timeline(timeline.clone());
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "module definition",
            &mut rejections,
        )?;
    }
    let mut menus_without_ccf = 0usize;
    for found in &corpus.menus {
        let Some((program, marker)) = menu_qualification(found) else {
            menus_without_ccf += 1;
            continue;
        };
        let text = read(found)?;
        let adapter = ConfigurationMenuAdapter::new(source(found, &text)?, program, marker)?
            .with_timeline(timeline.clone());
        export(
            &mut store,
            &mut bundle,
            &adapter,
            &text,
            "configuration menu",
            &mut rejections,
        )?;
    }
    println!(
        "  presence: {} module definition files, {} configuration menus ({} with no configuration description beside them, left out)",
        corpus.module_definitions.len(),
        corpus.menus.len(),
        menus_without_ccf
    );
    summary.push(bundle.finish()?);

    println!("\nwritten to {}:", out.display());
    for (name, manifests, records) in &summary {
        println!("  {name:<24} {manifests:>6} manifests {records:>8} records");
    }
    println!(
        "\nstore: {} sources, {} evidence, {} records",
        store.sources().iter().count(),
        store.evidence_count(),
        store.record_count()
    );
    if rejections.by_reason.is_empty() {
        println!("rejected: 0");
    } else {
        let total: usize = rejections.by_reason.values().sum();
        println!("rejected: {total} (by reason)");
        let mut reasons: Vec<_> = rejections.by_reason.iter().collect();
        reasons.sort_by(|left, right| right.1.cmp(left.1));
        for (reason, count) in reasons.iter().take(15) {
            println!("  {count:>6}  {reason}");
        }
    }
    Ok(())
}
