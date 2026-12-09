//! What a library costs in time and memory, phase by phase, and what it
//! answers (`ADR-0048`): load it, survey one car, describe with their help up
//! to twenty fault codes of every module the survey lists. Run it once on a
//! folder and once on a library file in separate processes and compare the
//! last line: the SHA-256 of everything the survey and the descriptions said.
//! Memory is read from `/proc/self/status`, so on Linux only.
//!
//! Usage: `library_memory <library dir> <programme> [model year]`

use app_contracts::VehicleContextInput;
use diagnostic_session::{vehicle_context, KnowledgeLibrary};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::time::Instant;

fn memory() -> String {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |name: &str| {
        status
            .lines()
            .find(|line| line.starts_with(name))
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|kb| kb.parse::<u64>().ok())
            .map(|kb| format!("{:.0} MB", kb as f64 / 1024.0))
            .unwrap_or_else(|| "?".to_string())
    };
    format!("in use {}, peak {}", field("VmRSS:"), field("VmHWM:"))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(directory), Some(programme)) = (args.first(), args.get(1)) else {
        eprintln!("usage: library_memory <library dir> <programme> [model year]");
        std::process::exit(2);
    };
    let input = VehicleContextInput {
        vehicle_program: programme.clone(),
        model_year: args.get(2).and_then(|year| year.parse().ok()),
        powertrain: None,
        variant: None,
        market: None,
        year_breakpoint: None,
    };

    let started = Instant::now();
    let mut library = KnowledgeLibrary::load_directory(Path::new(directory));
    println!(
        "load      {:6.1}s  {}  - {} records",
        started.elapsed().as_secs_f32(),
        memory(),
        library.snapshot().records
    );

    let started = Instant::now();
    library.ensure_programme(&input.vehicle_program);
    let survey = library.survey(&input);
    println!(
        "survey    {:6.1}s  {}  - {} modules, {} records",
        started.elapsed().as_secs_f32(),
        memory(),
        survey.modules.len(),
        library.snapshot().records
    );

    let started = Instant::now();
    let context = vehicle_context(&input);
    let mut said = Sha256::new();
    said.update(format!("{survey:?}").as_bytes());
    let mut described = 0usize;
    let mut with_help = 0usize;
    for module in &survey.modules {
        let codes: Vec<String> = library
            .dtc_codes_for(&module.ecu_family)
            .into_iter()
            .take(20)
            .map(str::to_string)
            .collect();
        for code in codes {
            let description =
                library.describe_dtc_with_help(&code, 0, &module.ecu_family, &context);
            described += 1;
            if !description.help.is_empty() {
                with_help += 1;
            }
            said.update(format!("{}|{code}|{description:?}\n", module.ecu_family).as_bytes());
        }
    }
    println!(
        "describe  {:6.1}s  {}  - {described} codes, {with_help} with help",
        started.elapsed().as_secs_f32(),
        memory()
    );
    println!("answers   {:x}", said.finalize());
}
