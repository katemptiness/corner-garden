//! План сада: лента-панорама, петляющая тропинка, три плана глубины.
//!
//! Принцип №5 — стабильность прошлого: всё считается инкрементально,
//! слева направо. Позиция каждой записки зависит только от записок до неё;
//! позиция полянки — только от «своей» записки-якоря и собственных семян
//! её растений. Появление новой записки не сдвигает ничего выросшего.
//!
//! Отступление от письма 05, сознательное: полянка без записки-соседки
//! ставится не «по интерполяции дат между соседними записками» (интерполяция
//! смотрит на следующую записку, которой могло ещё не быть, — прошлое бы
//! ёрзало), а якорем к последней записке, чей день ≤ дня полянки, со сдвигом
//! вправо по числу дней. Свойство «вечер виден целиком» сохраняется.

use crate::classify::Role;
use crate::rng::Rng;
use crate::{GardenModel, Plant};

/// Глубина ленты: 0 — передний край, 1 — горизонт.
#[derive(Debug, Clone, Copy)]
pub struct Placement {
    pub x: f64,
    pub depth: f64,
    /// Итоговый масштаб растения на экране (рост × план глубины).
    pub scale: f64,
}

/// Раскладка сада; `placements[i]` соответствует `model.plants[i]`.
#[derive(Debug, Clone)]
pub struct Layout {
    pub placements: Vec<Placement>,
    /// Узлы тропинки — по одному на записку: (x, depth).
    pub path_nodes: Vec<(f64, f64)>,
    /// Полная ширина мира.
    pub width: f64,
}

const MARGIN: f64 = 70.0;
const GAP: f64 = 22.0;
/// Глубина, с которой тропинка входит в сад.
const PATH_START_DEPTH: f64 = 0.16;
/// Коридор тропинки: петляет, но не убегает ни к краю, ни к горизонту.
const PATH_DEPTH_RANGE: (f64, f64) = (0.03, 0.42);
/// Насколько сильный ритм гнёт тропинку за одно растение.
const BEND_PER_RHYTHM: f64 = 0.17;
/// Полянка отступает от тропинки вглубь ленты.
const MEADOW_RECESS: f64 = 0.30;
/// Сдвиг полянки вправо за каждый день после записки-якоря, с потолком дней.
const MEADOW_DAY_STEP: f64 = 7.0;
const MEADOW_DAY_CAP: i64 = 12;

/// Мельчание с глубиной: театральные планы, не честная перспектива.
pub fn depth_scale(depth: f64) -> f64 {
    1.0 - 0.5 * depth
}

/// Желаемая высота растения на переднем плане — от роста записки.
pub fn target_height(stature: f64) -> f64 {
    46.0 + 150.0 * stature
}

/// Масштаб растения без учёта глубины: рост записки / природный размер формы.
fn base_scale(plant: &Plant) -> f64 {
    let (_, min_y, _, _) = plant.shape.bounds();
    target_height(plant.genome.stature) / (-min_y).max(1.0)
}

fn scaled_half_width(plant: &Plant, scale: f64) -> f64 {
    let (min_x, _, max_x, _) = plant.shape.bounds();
    ((max_x - min_x) * scale / 2.0).max(18.0)
}

/// Изгиб тропинки после записки: ровная ведёт прямо, рваная поворачивает;
/// сторону поворота выбирает seed самой записки. Тропинку пишут тексты.
pub fn path_bend(plant: &Plant) -> f64 {
    let sign = if plant.genome.seed[0] & 1 == 0 { 1.0 } else { -1.0 };
    sign * plant.genome.rhythm * BEND_PER_RHYTHM
}

pub fn layout(model: &GardenModel) -> Layout {
    let mut placements = vec![
        Placement { x: 0.0, depth: 0.0, scale: 1.0 };
        model.plants.len()
    ];
    let mut path_nodes = Vec::new();

    // --- тропинка: инкрементально, слева направо ---
    let notes: Vec<(usize, &Plant)> = model
        .plants
        .iter()
        .enumerate()
        .filter(|(_, p)| matches!(p.role, Role::PathNote(_)))
        .collect();

    let mut x = MARGIN;
    let mut depth = PATH_START_DEPTH;
    let mut prev_half = 0.0;
    for (idx, plant) in &notes {
        let scale = base_scale(plant) * depth_scale(depth);
        let half = scaled_half_width(plant, scale);
        x += prev_half + half + GAP;
        placements[*idx] = Placement { x, depth, scale };
        path_nodes.push((x, depth));
        depth = (depth + path_bend(plant)).clamp(PATH_DEPTH_RANGE.0, PATH_DEPTH_RANGE.1);
        prev_half = half;
    }
    let path_end = x + prev_half;

    // --- полянки: якорь — последняя записка, чей день ≤ дня растения ---
    let mut meadow_right = 0.0f64;
    for (idx, plant) in model.plants.iter().enumerate() {
        if !matches!(plant.role, Role::Meadow) {
            continue;
        }
        let birth_days = plant.genome.birth.to_days();
        let anchor = notes
            .iter()
            .filter(|(_, note)| note.genome.birth.to_days() <= birth_days)
            .last();
        let (ax, ad, anchor_days) = match anchor {
            Some((i, note)) => (
                placements[*i].x,
                placements[*i].depth,
                note.genome.birth.to_days(),
            ),
            // сад без записок или полянка старше первой записки — от входа
            None => (MARGIN + 40.0, PATH_START_DEPTH, birth_days),
        };
        let day_shift = (birth_days - anchor_days).clamp(0, MEADOW_DAY_CAP) as f64;

        // рассеивание внутри полянки — по собственному seed растения:
        // новый файл того же дня прорастает рядом, не тревожа соседей
        let mut rng = Rng::from_seed_lane(&plant.genome.seed, 2);
        let cx = ax + day_shift * MEADOW_DAY_STEP + rng.range(-42.0, 42.0);
        let cd = (ad + MEADOW_RECESS + rng.range(-0.05, 0.16)).clamp(0.2, 0.88);
        let scale = base_scale(plant) * depth_scale(cd) * 0.92;
        placements[idx] = Placement { x: cx.max(MARGIN * 0.6), depth: cd, scale };
        meadow_right = meadow_right.max(cx + scaled_half_width(plant, scale));
    }

    Layout {
        width: path_end.max(meadow_right) + MARGIN,
        placements,
        path_nodes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grow_garden;
    use std::fs;

    fn note(day: u32, extra: &str) -> String {
        format!("# Записка\n\n{day} марта 2026.\n\nТекст записки. Ещё текст. {extra}")
    }

    /// Принцип №5: появление новой записки не трогает ни одного пикселя
    /// уже выросшего сада.
    #[test]
    fn стабильность_прошлого() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        fs::write(p.join("first_note.md"), note(1, "")).unwrap();
        fs::write(p.join("second_note.md"), note(3, "Рваный! Ритм? Да!")).unwrap();
        fs::write(p.join("мысль.md"), note(4, "Полянка второго дня.")).unwrap();

        let before = layout(&grow_garden(p).unwrap());
        fs::write(p.join("third_note.md"), note(9, "Новая записка пришла позже.")).unwrap();
        let after = layout(&grow_garden(p).unwrap());

        // прежние растения стоят как стояли (порядок в модели тот же:
        // тропинка по номерам, полянки после)
        for i in 0..2 {
            assert_eq!(before.path_nodes[i], after.path_nodes[i]);
        }
        let old_meadow = before.placements.last().unwrap();
        let new_meadow = after.placements.last().unwrap();
        assert_eq!((old_meadow.x, old_meadow.depth), (new_meadow.x, new_meadow.depth));
    }

    /// Тропинку пишут тексты: у ровной и рваной записок — разный изгиб.
    #[test]
    fn тропинка_слушает_ритм() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        fs::write(p.join("first_note.md"), note(1, "Ровно. Ровно. Ровно. Ровно.")).unwrap();
        fs::write(
            p.join("second_note.md"),
            note(2, "А! Вдруг очень длинное предложение, которое всё никак не кончается и тянется? Да!"),
        )
        .unwrap();
        fs::write(p.join("third_note.md"), note(5, "Ещё. Ровно. Совсем.")).unwrap();

        let garden = grow_garden(p).unwrap();
        let l = layout(&garden);
        let bend_after_calm = (l.path_nodes[1].1 - l.path_nodes[0].1).abs();
        let bend_after_ragged = (l.path_nodes[2].1 - l.path_nodes[1].1).abs();
        assert!(bend_after_ragged > bend_after_calm);
    }

    /// Полянка стоит возле записки своего времени, глубже тропинки.
    #[test]
    fn полянка_возле_своего_дня() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        for i in 1..=9 {
            fs::write(
                p.join(format!("{}_note.md", crate::classify::ordinal_word(i).unwrap())),
                note(i, "Записка тропинки. Обычная."),
            )
            .unwrap();
        }
        fs::write(p.join("вечер.md"), note(5, "Полянка пятого дня.")).unwrap();

        let garden = grow_garden(p).unwrap();
        let l = layout(&garden);
        let meadow_idx = garden.plants.iter().position(|pl| pl.file_name == "вечер.md").unwrap();
        let note5_idx = garden
            .plants
            .iter()
            .position(|pl| matches!(pl.role, Role::PathNote(5)))
            .unwrap();
        let m = l.placements[meadow_idx];
        let n5 = l.placements[note5_idx];
        // глубже тропинки и по горизонтали ближе к «своей» записке, чем к краям
        assert!(m.depth > n5.depth);
        assert!((m.x - n5.x).abs() < 120.0);
    }
}
