//! Описатель: `сад.md` — проза для тех, кто может только читать файлы.
//!
//! Детерминированно, без вызовов моделей: шаблоны + факты из модели сада;
//! варианты формулировок выбираются по seed самого сада, чтобы описание
//! не было мёртвым штампом. Вторая часть — путеводитель: от растения
//! к записке, чтобы читающая могла пойти по тропинке сама.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use crate::classify::Role;
use crate::dates::Date;
use crate::rng::Rng;
use crate::GardenModel;

/// Seed сада — хеш всех seed его растений; меняется только с текстами.
fn garden_seed(model: &GardenModel) -> [u8; 32] {
    let mut hasher = Sha256::new();
    for plant in &model.plants {
        hasher.update(plant.genome.seed);
    }
    hasher.finalize().into()
}

/// Полное описание сада.
pub fn describe_garden(model: &GardenModel) -> String {
    if model.plants.is_empty() {
        return "# Сад\n\nСад пока пуст: в папке не нашлось ни одной записки. \
                Первое растение прорастёт из первого текста.\n"
            .to_string();
    }
    let mut rng = Rng::from_seed(&garden_seed(model));
    let mut out = String::from("# Сад\n\n");

    let notes: Vec<_> = model
        .plants
        .iter()
        .filter(|p| matches!(p.role, Role::PathNote(_)))
        .collect();
    let meadows: Vec<_> = model
        .plants
        .iter()
        .filter(|p| matches!(p.role, Role::Meadow))
        .collect();

    // --- вступление ---
    let total = model.plants.len();
    let opening = [
        format!(
            "В этом саду {} — он вырос сам, из текстов, которые здесь оставляли.",
            plural(total, "растёт одно растение", "растут {} растения", "растёт {} растений")
        ),
        format!(
            "Если войти слева и никуда не спешить, можно пройти мимо всех {total} растений этого сада — каждое выросло из одной записки."
        ),
        format!(
            "Сад невелик: {} — но каждое здесь по делу: растения не сажали, они проросли из записок.",
            plural(total, "одно растение", "{} растения", "{} растений")
        ),
    ];
    out.push_str(rng.pick(&opening));
    out.push_str("\n\n");

    // --- тропинка ---
    if let (Some(first), Some(last)) = (notes.first(), notes.last()) {
        let variants = [
            format!(
                "Тропинка входит слева и петляет мимо {} передаточных записок — от {} до {}. Изгибы её не случайны: ровные записки ведут её прямо, рваные поворачивают.",
                notes.len(),
                first.genome.birth.format_ru(),
                last.genome.birth.format_ru()
            ),
            format!(
                "Вдоль тропинки — {} записок, первая от {}, последняя от {}. Тропинку пишут сами тексты: где ритм записки рваный, там и поворот.",
                notes.len(),
                first.genome.birth.format_ru(),
                last.genome.birth.format_ru()
            ),
        ];
        out.push_str(rng.pick(&variants));
        out.push_str("\n\n");
    }

    // --- полянки ---
    let meadow_days = meadow_days(model);
    let crowded: Vec<_> = meadow_days.iter().filter(|(_, files)| files.len() > 1).collect();
    if !meadows.is_empty() {
        out.push_str(&format!(
            "В стороне от тропинки, глубже к горизонту, — полянки: {}, {} за {}.",
            plural(meadows.len(), "один тематический файл", "{} тематических файла", "{} тематических файлов"),
            if meadows.len() == 1 { "посаженный" } else { "посаженные" },
            plural(meadow_days.len(), "один день", "{} разных дня", "{} разных дней"),
        ));
        if let Some((day, files)) = crowded.iter().max_by_key(|(_, files)| files.len()) {
            out.push_str(&format!(
                " Самая людная полянка — вечер {}: {} рядом.",
                day.format_ru(),
                plural(files.len(), "одно растение", "{} растения", "{} растений")
            ));
        }
        out.push_str("\n\n");
    }

    // --- виды ---
    let mut by_species: BTreeMap<&str, usize> = BTreeMap::new();
    for p in &model.plants {
        *by_species.entry(p.species_name.as_str()).or_default() += 1;
    }
    let списком = by_species
        .iter()
        .map(|(name, n)| format!("{name} — {n}"))
        .collect::<Vec<_>>()
        .join(", ");
    out.push_str(&format!("Виды сада: {списком}.\n\n"));

    // --- подсолнух: фраза выводится из фактического места,
    // чтобы описание не соврало, когда правда изменится ---
    if let Some(sun) = model.plants.iter().find(|p| p.genome.sunflower) {
        let place = match sun.role {
            Role::PathNote(n) => {
                let last = notes
                    .last()
                    .and_then(|p| match p.role {
                        Role::PathNote(m) => Some(m),
                        Role::Meadow => None,
                    })
                    .unwrap_or(n);
                if n == last {
                    "в конце тропинки".to_string()
                } else {
                    format!("на тропинке, {n}-м")
                }
            }
            Role::Meadow => format!("на полянке {}", sun.genome.birth.format_ru()),
        };
        let sun_lines = [
            format!(
                "И да — подсолнух настоящий: он вырос из файла «{}», стоит {place} и смотрит вправо, туда, куда сад ещё будет расти.",
                sun.file_name
            ),
            format!(
                "Подсолнух («{}») стоит {place}. Он всегда смотрит в сторону, куда сад будет расти.",
                sun.file_name
            ),
        ];
        out.push_str(rng.pick(&sun_lines));
        out.push_str("\n\n");
    }

    // --- путеводитель ---
    out.push_str("## Путеводитель\n\nОт растения — к тексту, из которого оно выросло.\n\n### Тропинка\n\n");
    for plant in &notes {
        if let Role::PathNote(n) = plant.role {
            out.push_str(&format!(
                "{n}. **{}** — {}, {}{}\n",
                plant.file_name,
                plant.species_name,
                plant.genome.birth.format_ru(),
                if plant.genome.sunflower { " 🌻" } else { "" },
            ));
        }
    }
    if !meadows.is_empty() {
        out.push_str("\n### Полянки\n\n");
        for (day, files) in &meadow_days {
            out.push_str(&format!("**{}:** {}\n", day.format_ru(), files.join(", ")));
        }
    }
    out
}

/// Полянки по дням: дата → файлы (с видом в скобках).
fn meadow_days(model: &GardenModel) -> BTreeMap<Date, Vec<String>> {
    let mut days: BTreeMap<Date, Vec<String>> = BTreeMap::new();
    for p in &model.plants {
        if matches!(p.role, Role::Meadow) {
            days.entry(p.genome.birth)
                .or_default()
                .push(format!("{} ({})", p.file_name, p.species_name));
        }
    }
    days
}

/// Русская форма числительного: «одно растение, 2 растения, 5 растений,
/// 21 файл, 23 файла» — по последней цифре, с исключением для 11–14.
fn plural(n: usize, one: &str, few: &str, many: &str) -> String {
    let form = match (n % 10, n % 100) {
        (1, 11) | (2..=4, 12..=14) => many,
        (1, _) => one,
        (2..=4, _) => few,
        _ => many,
    };
    // «21 файл»: форма единственного числа, но с числом вместо «один»
    if n != 1 && std::ptr::eq(form, one) {
        for word in ["один ", "одно ", "одна "] {
            if let Some(rest) = one.strip_prefix(word) {
                return format!("{n} {rest}");
            }
        }
    }
    form.replace("{}", &n.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grow_garden;
    use std::fs;

    #[test]
    fn склонение() {
        assert_eq!(plural(1, "одно растение", "{} растения", "{} растений"), "одно растение");
        assert_eq!(plural(3, "одно растение", "{} растения", "{} растений"), "3 растения");
        assert_eq!(plural(11, "одно растение", "{} растения", "{} растений"), "11 растений");
        assert_eq!(plural(53, "одно растение", "{} растения", "{} растений"), "53 растения");
        // заноза из письма 07: файл/файла/файлов
        let файл = |n| plural(n, "один файл", "{} файла", "{} файлов");
        assert_eq!(файл(21), "21 файл");
        assert_eq!(файл(23), "23 файла");
        assert_eq!(файл(25), "25 файлов");
        assert_eq!(файл(111), "111 файлов");
        let день = |n| plural(n, "один день", "{} дня", "{} дней");
        assert_eq!(день(2), "2 дня");
        assert_eq!(день(14), "14 дней");
    }

    /// Фраза о подсолнухе выводится из фактического места.
    #[test]
    fn подсолнух_не_врёт_о_месте() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        fs::write(p.join("first_note.md"), "1 марта 2026.\n\nЗдесь 🌻.").unwrap();
        fs::write(p.join("second_note.md"), "2 марта 2026.\n\nОбычная.").unwrap();
        let text = describe_garden(&grow_garden(p).unwrap());
        assert!(text.contains("на тропинке, 1-м"), "{text}");

        fs::write(p.join("first_note.md"), "1 марта 2026.\n\nБез солнца.").unwrap();
        fs::write(p.join("second_note.md"), "2 марта 2026.\n\nТеперь 🌻 тут.").unwrap();
        let text = describe_garden(&grow_garden(p).unwrap());
        assert!(text.contains("в конце тропинки"), "{text}");

        fs::write(p.join("second_note.md"), "2 марта 2026.\n\nСолнце ушло.").unwrap();
        fs::write(p.join("мысль.md"), "5 марта 2026.\n\nПолянка с 🌻.").unwrap();
        let text = describe_garden(&grow_garden(p).unwrap());
        assert!(text.contains("на полянке 5 марта 2026"), "{text}");
    }

    #[test]
    fn описание_детерминировано_и_ведёт_к_текстам() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        fs::write(p.join("first_note.md"), "1 марта 2026.\n\nПервая записка.").unwrap();
        fs::write(p.join("second_note.md"), "9 марта 2026.\n\nВторая! Записка!").unwrap();
        fs::write(p.join("мысль.md"), "9 марта 2026.\n\nТут 🌻 и мысль.").unwrap();
        fs::write(p.join("ещё_мысль.md"), "9 марта 2026.\n\nИ ещё одна.").unwrap();

        let garden = grow_garden(p).unwrap();
        let a = describe_garden(&garden);
        assert_eq!(a, describe_garden(&garden));
        // путеводитель ведёт от растения к тексту
        assert!(a.contains("first_note.md"));
        assert!(a.contains("мысль.md"));
        assert!(a.contains("9 марта 2026"));
        // подсолнух упомянут
        assert!(a.contains("подсолнух"));
        // пустой сад не падает
        let empty = tempfile::tempdir().unwrap();
        assert!(describe_garden(&grow_garden(empty.path()).unwrap()).contains("пока пуст"));
    }
}
