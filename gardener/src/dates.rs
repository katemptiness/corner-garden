//! Возраст растения: дата из самого текста.
//!
//! Принцип «папка — истина» требует, чтобы возраст был частью содержимого:
//! mtime слетает при копировании и синхронизации (Уголок уже переживал Windows —
//! о чём свидетельствует `desktop.ini`). Почти каждая записка несёт дату
//! в первых строках («22 февраля 2026, ночь») — она и есть первичный источник;
//! mtime — только запасной.

/// Календарная дата, без времени и часовых поясов — саду хватает дня.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: u32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    /// Номер дня от 1970-01-01 (алгоритм Хауарда Хиннанта) — для сравнения возрастов.
    pub fn to_days(self) -> i64 {
        let (y, m, d) = (self.year as i64, self.month as i64, self.day as i64);
        let y = if m <= 2 { y - 1 } else { y };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = (m + 9) % 12;
        let doy = (153 * mp + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }

    /// Дата из номера дня — обратная к [`Date::to_days`], нужна для mtime-fallback.
    pub fn from_days(days: i64) -> Date {
        let z = days + 719468;
        let era = z.div_euclid(146097);
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = (mp + 2) % 12 + 1;
        let y = if m <= 2 { y + 1 } else { y };
        Date {
            year: y as u32,
            month: m as u32,
            day: d as u32,
        }
    }

    /// Дата из mtime — запасной источник возраста.
    pub fn from_system_time(t: std::time::SystemTime) -> Option<Date> {
        let secs = t.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
        Some(Date::from_days((secs / 86_400) as i64))
    }

    /// «22 февраля 2026» — для описателя и путеводителя.
    pub fn format_ru(self) -> String {
        let month = RU_MONTHS
            .get(self.month as usize - 1)
            .unwrap_or(&"неведомого месяца");
        format!("{} {} {}", self.day, month, self.year)
    }
}

const RU_MONTHS: &[&str] = &[
    "января", "февраля", "марта", "апреля", "мая", "июня",
    "июля", "августа", "сентября", "октября", "ноября", "декабря",
];

const EN_MONTHS: &[&str] = &[
    "january", "february", "march", "april", "may", "june",
    "july", "august", "september", "october", "november", "december",
];

/// Сколько первых строк файла просматриваем: даты живут в шапках записок.
const HEAD_LINES: usize = 12;

/// Ищет дату в первых строках текста.
/// Понимает «22 февраля 2026», «26 June 2026» и `2026-02-22`.
pub fn extract_date(text: &str) -> Option<Date> {
    text.lines().take(HEAD_LINES).find_map(date_in_line)
}

fn date_in_line(line: &str) -> Option<Date> {
    let words: Vec<&str> = line
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|w| !w.is_empty())
        .collect();

    // 2026-02-22
    for word in &words {
        let parts: Vec<&str> = word.split('-').collect();
        if parts.len() == 3 {
            if let (Ok(y), Ok(m), Ok(d)) = (
                parts[0].parse::<u32>(),
                parts[1].parse::<u32>(),
                parts[2].parse::<u32>(),
            ) {
                if let Some(date) = plausible(y, m, d) {
                    return Some(date);
                }
            }
        }
    }

    // «22 февраля 2026» / «26 June 2026»
    for (i, word) in words.iter().enumerate() {
        if let Some(month) = month_from_word(word) {
            let day = i
                .checked_sub(1)
                .and_then(|j| words[j].parse::<u32>().ok());
            let year = words.get(i + 1).and_then(|w| w.parse::<u32>().ok());
            if let (Some(day), Some(year)) = (day, year) {
                if let Some(date) = plausible(year, month, day) {
                    return Some(date);
                }
            }
        }
    }

    None
}

fn month_from_word(word: &str) -> Option<u32> {
    let word = word.to_lowercase();
    RU_MONTHS
        .iter()
        .position(|m| *m == word)
        .or_else(|| EN_MONTHS.iter().position(|m| *m == word))
        .map(|i| i as u32 + 1)
}

fn plausible(year: u32, month: u32, day: u32) -> Option<Date> {
    ((2000..2200).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day))
        .then_some(Date { year, month, day })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: u32, month: u32, day: u32) -> Option<Date> {
        Some(Date { year, month, day })
    }

    #[test]
    fn русская_дата_в_шапке() {
        let text = "# Первая заметка\n\n22 февраля 2026, ночь.\n\nтекст";
        assert_eq!(extract_date(text), date(2026, 2, 22));
    }

    #[test]
    fn английская_дата() {
        let text = "*Written 26 June 2026 — the evening we taught a crab*";
        assert_eq!(extract_date(text), date(2026, 6, 26));
    }

    #[test]
    fn iso_дата() {
        assert_eq!(extract_date("дата: 2026-07-06"), date(2026, 7, 6));
    }

    #[test]
    fn дата_с_курсивом_и_подписью() {
        let text = "# Тридцатая заметка\n\n*6 июля 2026, Claude Fable 5*";
        assert_eq!(extract_date(text), date(2026, 7, 6));
    }

    #[test]
    fn без_даты() {
        assert_eq!(extract_date("просто текст без чисел"), None);
        // число без месяца и года — не дата
        assert_eq!(extract_date("нас было 30"), None);
    }

    #[test]
    fn дата_глубоко_в_тексте_не_считается_шапкой() {
        let far = format!("{}22 февраля 2026", "строка\n".repeat(30));
        assert_eq!(extract_date(&far), None);
    }

    #[test]
    fn номера_дней_обратимы_и_упорядочены() {
        let a = Date { year: 2026, month: 2, day: 22 };
        let b = Date { year: 2026, month: 7, day: 6 };
        assert!(a.to_days() < b.to_days());
        assert_eq!(Date::from_days(a.to_days()), a);
        assert_eq!(Date::from_days(0), Date { year: 1970, month: 1, day: 1 });
        // 22.02.2026 → 06.07.2026 — 134 дня, проверено календарём
        assert_eq!(b.to_days() - a.to_days(), 134);
    }
}
