//! `gardener` — движок Сада.
//!
//! Чистая функция: папка текстов → модель сада → SVG / проза.
//! Канонический конвейер: [`scan`] → [`classify`] → [`genome`] → [`species`] →
//! [`grow`] → [`render`] / [`describe`]; [`prep`] и [`rng`] — их подмастерья.
//!
//! Нерушимые принципы (см. `docs/архитектура.md`, §2):
//! папка — истина; детерминизм; три уровня доступа; тишина.

pub mod classify;
pub mod dates;
pub mod describe;
pub mod genome;
pub mod grow;
pub mod layout;
pub mod palette;
pub mod prep;
pub mod render;
pub mod rng;
pub mod scan;
pub mod species;

use std::path::Path;

/// Уголок — сад по умолчанию растёт из него (CLI и окно).
pub const DEFAULT_CORNER: &str = "/Users/katemptiness/Documents/Claude's Corner";

use classify::{classify, Role};
use dates::{extract_date, Date};
use genome::{plant_genome, BirthSource, PlantGenome};
use grow::PlantShape;

/// Растение сада: файл, его геном и выросшие из него пути.
#[derive(Debug, Clone)]
pub struct Plant {
    pub file_name: String,
    pub role: Role,
    pub genome: PlantGenome,
    pub species_name: String,
    pub shape: PlantShape,
}

impl Plant {
    /// Роль для data-атрибутов SVG.
    pub fn role_slug(&self) -> &'static str {
        match self.role {
            Role::PathNote(_) => "path-note",
            Role::Meadow => "meadow",
        }
    }
}

/// Модель сада. Порядок растений: тропинка по номерам записок,
/// затем полянки — по дню рождения (посаженные в один день стоят рядом).
#[derive(Debug, Clone)]
pub struct GardenModel {
    pub plants: Vec<Plant>,
}

/// День рождения файла: дата из текста, mtime — запасной источник.
fn birth_of(file: &scan::SourceFile) -> (Date, BirthSource) {
    match extract_date(&file.content) {
        Some(d) => (d, BirthSource::Text),
        None => (
            Date::from_system_time(file.mtime)
                .unwrap_or(Date { year: 1970, month: 1, day: 1 }),
            BirthSource::Mtime,
        ),
    }
}

/// Весь конвейер: папка → модель сада.
pub fn grow_garden(corner: &Path) -> std::io::Result<GardenModel> {
    let files = scan::scan_dir(corner)?;
    let births: Vec<(Date, BirthSource)> = files.iter().map(birth_of).collect();
    let oldest = births.iter().map(|(d, _)| *d).min();
    let newest = births.iter().map(|(d, _)| *d).max();
    let (oldest, newest) = match (oldest, newest) {
        (Some(o), Some(n)) => (o, n),
        _ => return Ok(GardenModel { plants: Vec::new() }),
    };

    let all = species::all_species();
    let mut plants: Vec<Plant> = files
        .iter()
        .zip(births)
        .map(|(file, (birth, birth_source))| {
            let file_name = file
                .path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let genome = plant_genome(&file.content, birth, birth_source, oldest, newest);
            let sp = species::choose_species(&all, &genome);
            let shape = grow::grow(sp, &genome);
            Plant {
                role: classify(&file_name),
                file_name,
                species_name: sp.name.clone(),
                genome,
                shape,
            }
        })
        .collect();

    plants.sort_by(|a, b| match (a.role, b.role) {
        (Role::PathNote(x), Role::PathNote(y)) => x.cmp(&y),
        (Role::PathNote(_), Role::Meadow) => std::cmp::Ordering::Less,
        (Role::Meadow, Role::PathNote(_)) => std::cmp::Ordering::Greater,
        (Role::Meadow, Role::Meadow) => (a.genome.birth, &a.file_name).cmp(&(b.genome.birth, &b.file_name)),
    });

    Ok(GardenModel { plants })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn тропинка_перед_полянками_и_по_порядку() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        fs::write(p.join("second_note.md"), "# Вторая\n\n2 марта 2026.\n\nТекст.").unwrap();
        fs::write(p.join("first_note.md"), "# Первая\n\n1 марта 2026.\n\nТекст.").unwrap();
        fs::write(p.join("мысль.md"), "# Мысль\n\n5 января 2026.\n\nРанняя, но тематическая.").unwrap();

        let garden = grow_garden(p).unwrap();
        let names: Vec<&str> = garden.plants.iter().map(|p| p.file_name.as_str()).collect();
        assert_eq!(names, vec!["first_note.md", "second_note.md", "мысль.md"]);
    }

    #[test]
    fn возраст_из_текста_а_не_из_mtime() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        // самая старая по тексту записка записана в файл последней —
        // mtime врёт, текст говорит правду
        fs::write(p.join("свежая.md"), "1 июля 2026.\n\nСвежая.").unwrap();
        fs::write(p.join("старая.md"), "22 февраля 2026.\n\nСтарая.").unwrap();

        let garden = grow_garden(p).unwrap();
        let by_name = |n: &str| garden.plants.iter().find(|pl| pl.file_name == n).unwrap();
        assert_eq!(by_name("старая.md").genome.maturity, 1.0);
        assert_eq!(by_name("свежая.md").genome.maturity, 0.0);
        assert_eq!(by_name("старая.md").genome.birth_source, genome::BirthSource::Text);
    }
}
