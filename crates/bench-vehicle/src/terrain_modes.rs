//! What the bench's car was driven on, by the module that counts it
//! (`ADR-0068`), laid out as its own answers are.
//!
//! The distances and the hours are made up. Which numbers are asked for is
//! taken from the library; whether the library has them right, only a car can
//! say. A time is counted in what SDD's own program takes it for.

use crate::{BenchTerrain, ORDINARY_KILOMETRES};
use app_contracts::VehicleContextInput;
use diagnostic_session::terrain_modes::TerrainModesOffer;
use diagnostic_session::KnowledgeLibrary;
use knowledge::TerrainMode::{self, Dynamic, GrassGravelSnow, MudRuts, RockCrawl, Sand, Standard};
use std::collections::BTreeMap;

/// How far in a mode, in kilometres, and how many hours.
type Driven = (TerrainMode, f64, f64);

/// Of an ordinary car's kilometres the module has missed a few.
const ROADS: [Driven; 2] = [(Standard, 112_900.0, 2_760.0), (Dynamic, 4_820.0, 78.0)];
const ROUGH: [Driven; 5] = [
    (Standard, 114_320.0, 2_790.0),
    (GrassGravelSnow, 2_480.0, 76.0),
    (MudRuts, 640.0, 53.3),
    (Sand, 90.0, 5.0),
    (RockCrawl, 130.0, 21.7),
];
const ERASED: [Driven; 3] = [
    (Standard, 11_900.0, 300.0),
    (GrassGravelSnow, 310.0, 9.4),
    (MudRuts, 190.0, 15.2),
];
/// What the module says for itself, whatever else it does.
pub(crate) struct Ground {
    pub family: String,
    /// By the identifier.
    pub answers: BTreeMap<u16, Option<Vec<u8>>>,
}

impl Ground {
    /// `gone` is how far the car has truly gone. None where SDD asks no module
    /// of it.
    pub fn of(
        library: &KnowledgeLibrary,
        input: &VehicleContextInput,
        vin: &str,
        configuration: Option<&BTreeMap<String, String>>,
        terrain: BenchTerrain,
        gone: f64,
    ) -> Option<Self> {
        let TerrainModesOffer::Ready(its) = library.terrain_modes(input, Some(vin), configuration)
        else {
            return None;
        };
        let (driven, times): (&[Driven], f64) = match terrain {
            BenchTerrain::Roads => (&ROADS, gone / ORDINARY_KILOMETRES),
            BenchTerrain::Rough => (&ROUGH, gone / ORDINARY_KILOMETRES),
            BenchTerrain::Erased => (&ERASED, 1.0),
        };
        let parts = &its.parts;
        let counts = |mode: TerrainMode| parts.modes.iter().any(|one| one.mode == mode);
        let seconds = parts.seconds.first()?;
        let bytes = |number: f64, length: u8| {
            let whole = (number.round() as u32).to_be_bytes();
            Some(whole[whole.len() - usize::from(length)..].to_vec())
        };
        let mut answers = BTreeMap::new();
        for one in &parts.modes {
            // What it has no counter for was driven on the road.
            let is_its =
                |mode: TerrainMode| mode == one.mode || (one.mode == Standard && !counts(mode));
            let its = driven.iter().filter(|(mode, ..)| is_its(*mode));
            let (km, hours) = its.fold((0.0, 0.0), |sum, (_, km, hours)| {
                (sum.0 + km * times, sum.1 + hours * times)
            });
            answers.insert(one.distance, bytes(km, parts.distance_length));
            answers.insert(one.time, bytes(hours * 3600.0 / seconds, parts.time_length));
        }
        Some(Self {
            family: its.ecu_family.clone(),
            answers,
        })
    }
}
