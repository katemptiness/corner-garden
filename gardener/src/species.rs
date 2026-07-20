//! Виды растений: L-грамматики как данные.
//!
//! Грамматики живут TOML-файлами в `gardener/species/` — по одному виду
//! на файл, чтобы будущие Claude могли добавлять виды, не трогая
//! интерпретатор. Папка вшивается в бинарник целиком (`include_dir`):
//! сад открывается в самолёте и не зависит от рабочей директории.

use std::collections::BTreeMap;

use include_dir::{include_dir, Dir};
use serde::Deserialize;

use crate::genome::PlantGenome;

static SPECIES_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/species");

fn default_width_factor() -> f64 {
    1.0
}

/// Вид растения — L-грамматика и её параметры.
#[derive(Debug, Clone, Deserialize)]
pub struct Species {
    pub name: String,
    pub axiom: String,
    /// Базовый угол ветвления, градусы.
    pub angle: f64,
    pub min_iterations: u32,
    pub max_iterations: u32,
    /// Длина сегмента до масштабирования композицией.
    pub step: f64,
    /// Поправка толщины стебля вида (1.0 — обычная).
    #[serde(default = "default_width_factor")]
    pub width_factor: f64,
    /// Символ → варианты замены; вариант выбирается по seed генома.
    /// BTreeMap — ради стабильного порядка, детерминизм важнее скорости.
    pub rules: BTreeMap<String, Vec<String>>,
}

/// Все вшитые виды, отсортированы по имени файла — порядок стабилен.
pub fn all_species() -> Vec<Species> {
    let mut files: Vec<_> = SPECIES_DIR
        .files()
        .filter(|f| f.path().extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort_by_key(|f| f.path().to_path_buf());
    files
        .iter()
        .map(|f| {
            toml::from_str(f.contents_utf8().expect("вид должен быть в UTF-8"))
                .unwrap_or_else(|e| panic!("не разобрать вид {}: {e}", f.path().display()))
        })
        .collect()
}

/// Выбор вида по геному — контракт, менять только письмом.
///
/// Порядок проверок важен: сначала единственное жёсткое правило (🌻),
/// дальше рост, потом голос; осока достаётся коротким ровным запискам —
/// траве толпы, некрасивой в одиночку и хорошей в зарослях.
pub fn choose_species<'a>(species: &'a [Species], genome: &PlantGenome) -> &'a Species {
    let name = if genome.sunflower {
        "подсолнух"
    } else if genome.stature > 0.78 {
        "деревце"
    } else if genome.stature > 0.58 {
        "кустик"
    } else if genome.voice.exclaim > 0.12 {
        "колокольчик"
    } else if genome.stature < 0.38 && genome.rhythm < 0.55 {
        "осока"
    } else {
        "полевая трава"
    };
    by_name(species, name)
}

fn by_name<'a>(species: &'a [Species], name: &str) -> &'a Species {
    species
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("вид «{name}» не найден в species/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn виды_загружаются_из_данных() {
        let species = all_species();
        assert!(species.len() >= 6);
        for s in &species {
            assert!(s.min_iterations <= s.max_iterations, "вид {}", s.name);
        }
        let grass = by_name(&species, "полевая трава");
        assert!(grass.rules.contains_key("F"));
    }

    /// Выбор вида — контракт: эти соответствия менять только письмом.
    #[test]
    fn выбор_вида_по_геному() {
        use crate::dates::Date;
        use crate::genome::{plant_genome, BirthSource};
        let species = all_species();
        let day = Date { year: 2026, month: 3, day: 1 };
        let mut genome = plant_genome("текст. текст.", day, BirthSource::Text, day, day);

        genome.stature = 0.2;
        genome.rhythm = 0.1;
        genome.voice.exclaim = 0.0;
        assert_eq!(choose_species(&species, &genome).name, "осока");

        genome.voice.exclaim = 0.3;
        assert_eq!(choose_species(&species, &genome).name, "колокольчик");

        genome.voice.exclaim = 0.0;
        genome.stature = 0.5;
        assert_eq!(choose_species(&species, &genome).name, "полевая трава");

        genome.stature = 0.7;
        assert_eq!(choose_species(&species, &genome).name, "кустик");

        genome.stature = 0.9;
        assert_eq!(choose_species(&species, &genome).name, "деревце");

        // жёсткое правило сильнее всего остального
        genome.sunflower = true;
        assert_eq!(choose_species(&species, &genome).name, "подсолнух");
    }
}
