//! Палитра: сезон (реальная дата, переопределяется) × время суток.
//!
//! Для снимков — фиксированный тёплый вечер; живое время — забота окна.
//! Все цвета приглушённые: ботанические зарисовки, не стикеры.

use crate::dates::Date;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeOfDay {
    Morning,
    Day,
    Evening,
    Night,
}

impl Season {
    pub fn from_date(date: Date) -> Season {
        match date.month {
            3..=5 => Season::Spring,
            6..=8 => Season::Summer,
            9..=11 => Season::Autumn,
            _ => Season::Winter,
        }
    }

    pub fn parse(s: &str) -> Option<Season> {
        Some(match s.to_lowercase().as_str() {
            "весна" | "spring" => Season::Spring,
            "лето" | "summer" => Season::Summer,
            "осень" | "autumn" | "fall" => Season::Autumn,
            "зима" | "winter" => Season::Winter,
            _ => return None,
        })
    }
}

impl TimeOfDay {
    pub fn parse(s: &str) -> Option<TimeOfDay> {
        Some(match s.to_lowercase().as_str() {
            "утро" | "morning" => TimeOfDay::Morning,
            "день" | "day" => TimeOfDay::Day,
            "вечер" | "evening" => TimeOfDay::Evening,
            "ночь" | "night" => TimeOfDay::Night,
            _ => return None,
        })
    }
}

/// Все цвета сада. Строки — `#rrggbb`.
#[derive(Debug, Clone)]
pub struct Palette {
    pub sky_top: String,
    pub sky_bottom: String,
    pub ground: String,
    pub ground_line: String,
    pub path: String,
    pub stem: String,
    pub leaf: String,
    pub bloom: String,
    pub sun_petal: String,
    pub sun_core: String,
    pub silhouette: String,
}

/// База сезона — дневной свет; время суток накладывается поверх.
fn season_base(season: Season) -> Palette {
    match season {
        Season::Spring => pal("#dce8e0", "#f1efdb", "#a89a7c", "#8f8266", "#cec19f", "#5c6b47", "#7f9c62", "#bd8fa0", "#d9c26a", "#6b5335", "#9aab88"),
        Season::Summer => pal("#d7e3e6", "#f2ecd4", "#a5916f", "#8c7a5c", "#cfc0a0", "#53613f", "#74875a", "#c9884f", "#d9b959", "#5f4a2e", "#8a9c78"),
        Season::Autumn => pal("#e3ddd0", "#f0e2c8", "#a08a66", "#877353", "#c4b294", "#6b5c3f", "#a58a4e", "#b5713f", "#d3a94f", "#5c452a", "#a3906c"),
        Season::Winter => pal("#dfe3e8", "#eff0ec", "#c2c5c9", "#a7abb0", "#d4d6d8", "#5d6468", "#8e9a94", "#a98f9b", "#c2b287", "#6a6353", "#aab2b8"),
    }
}

/// Свет времени суток: к чему и насколько тянутся цвета сезона.
pub fn palette(season: Season, time: TimeOfDay) -> Palette {
    let base = season_base(season);
    match time {
        TimeOfDay::Day => base,
        TimeOfDay::Morning => Palette {
            sky_top: mix(&base.sky_top, "#e9eef2", 0.4),
            sky_bottom: mix(&base.sky_bottom, "#f6f2e4", 0.35),
            leaf: mix(&base.leaf, "#93a687", 0.2),
            silhouette: mix(&base.silhouette, "#b6c0bb", 0.35),
            ..base
        },
        TimeOfDay::Evening => Palette {
            sky_top: mix(&base.sky_top, "#e0bd8a", 0.42),
            sky_bottom: mix(&base.sky_bottom, "#eccf9e", 0.5),
            ground: mix(&base.ground, "#96805f", 0.3),
            path: mix(&base.path, "#d3b98a", 0.35),
            leaf: mix(&base.leaf, "#87875a", 0.25),
            bloom: mix(&base.bloom, "#c78d55", 0.2),
            silhouette: mix(&base.silhouette, "#8a7a63", 0.4),
            ..base
        },
        TimeOfDay::Night => Palette {
            sky_top: mix(&base.sky_top, "#2c3547", 0.82),
            sky_bottom: mix(&base.sky_bottom, "#49546a", 0.72),
            ground: mix(&base.ground, "#3d4350", 0.62),
            ground_line: mix(&base.ground_line, "#333947", 0.6),
            path: mix(&base.path, "#68707f", 0.55),
            stem: mix(&base.stem, "#2b3336", 0.5),
            leaf: mix(&base.leaf, "#43505b", 0.55),
            bloom: mix(&base.bloom, "#8a7f92", 0.5),
            sun_petal: mix(&base.sun_petal, "#8f8a6d", 0.55),
            sun_core: mix(&base.sun_core, "#3a3630", 0.5),
            silhouette: mix(&base.silhouette, "#28313e", 0.62),
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn pal(
    sky_top: &str, sky_bottom: &str, ground: &str, ground_line: &str, path: &str,
    stem: &str, leaf: &str, bloom: &str, sun_petal: &str, sun_core: &str, silhouette: &str,
) -> Palette {
    Palette {
        sky_top: sky_top.into(),
        sky_bottom: sky_bottom.into(),
        ground: ground.into(),
        ground_line: ground_line.into(),
        path: path.into(),
        stem: stem.into(),
        leaf: leaf.into(),
        bloom: bloom.into(),
        sun_petal: sun_petal.into(),
        sun_core: sun_core.into(),
        silhouette: silhouette.into(),
    }
}

/// Смешение цветов: `t` — доля второго.
pub fn mix(a: &str, b: &str, t: f64) -> String {
    let (ar, ag, ab) = rgb(a);
    let (br, bg, bb) = rgb(b);
    let ch = |x: f64, y: f64| ((x + (y - x) * t).round() as u8).min(255);
    format!("#{:02x}{:02x}{:02x}", ch(ar, br), ch(ag, bg), ch(ab, bb))
}

fn rgb(hex: &str) -> (f64, f64, f64) {
    let h = hex.trim_start_matches('#');
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f64;
    (byte(0), byte(2), byte(4))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn сезон_из_даты() {
        assert_eq!(Season::from_date(Date { year: 2026, month: 7, day: 20 }), Season::Summer);
        assert_eq!(Season::from_date(Date { year: 2026, month: 12, day: 1 }), Season::Winter);
    }

    #[test]
    fn смешение_цветов() {
        assert_eq!(mix("#000000", "#ffffff", 0.5), "#808080");
        assert_eq!(mix("#204060", "#204060", 0.9), "#204060");
    }

    #[test]
    fn сезоны_и_время_различимы() {
        let летний_вечер = palette(Season::Summer, TimeOfDay::Evening);
        let зимний_вечер = palette(Season::Winter, TimeOfDay::Evening);
        let летняя_ночь = palette(Season::Summer, TimeOfDay::Night);
        assert_ne!(летний_вечер.leaf, зимний_вечер.leaf);
        assert_ne!(летний_вечер.sky_top, летняя_ночь.sky_top);
    }
}
