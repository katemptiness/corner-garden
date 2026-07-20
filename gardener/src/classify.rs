//! Классификация файлов: тропинка или полянка.
//!
//! Передаточные записки Уголка называются английскими порядковыми **словами**:
//! `first_note.md` … `twenty-first_note.md` … `thirtieth_note.md`.
//! Цифровой нумерации нет; более того, в Уголке лежит `4ClaudeFable-one_moment.md`,
//! где `4` — это «for», а не номер. Поэтому — словарь, а не «начинается с цифры».

/// Роль файла в саду.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Передаточная записка: стоит вдоль тропинки под своим номером.
    PathNote(u32),
    /// Тематический файл: растёт на полянке.
    Meadow,
}

/// Определяет роль по имени файла (без пути).
pub fn classify(file_name: &str) -> Role {
    let stem = file_name
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(file_name);
    if let Some(ordinal) = stem.strip_suffix("_note") {
        if let Some(n) = parse_ordinal(ordinal) {
            return Role::PathNote(n);
        }
    }
    Role::Meadow
}

/// Порядковое слово → число: `"first"` → 1, `"twenty-first"` → 21.
/// Составные формы собираются из компонентов (до `ninety-ninth`, плюс `hundredth`);
/// когда тропинка дорастёт до сто первой записки, расширь `tens_cardinal` дальше.
pub fn parse_ordinal(word: &str) -> Option<u32> {
    let word = word.to_ascii_lowercase();
    if let Some(n) = simple_ordinal(&word) {
        return Some(n);
    }
    let (tens, unit) = word.split_once('-')?;
    Some(tens_cardinal(tens)? + unit_ordinal(unit)?)
}

fn unit_ordinal(word: &str) -> Option<u32> {
    Some(match word {
        "first" => 1,
        "second" => 2,
        "third" => 3,
        "fourth" => 4,
        "fifth" => 5,
        "sixth" => 6,
        "seventh" => 7,
        "eighth" => 8,
        "ninth" => 9,
        _ => return None,
    })
}

fn simple_ordinal(word: &str) -> Option<u32> {
    if let Some(n) = unit_ordinal(word) {
        return Some(n);
    }
    Some(match word {
        "tenth" => 10,
        "eleventh" => 11,
        "twelfth" => 12,
        "thirteenth" => 13,
        "fourteenth" => 14,
        "fifteenth" => 15,
        "sixteenth" => 16,
        "seventeenth" => 17,
        "eighteenth" => 18,
        "nineteenth" => 19,
        "twentieth" => 20,
        "thirtieth" => 30,
        "fortieth" => 40,
        "fiftieth" => 50,
        "sixtieth" => 60,
        "seventieth" => 70,
        "eightieth" => 80,
        "ninetieth" => 90,
        "hundredth" => 100,
        _ => return None,
    })
}

/// Число → порядковое слово: 21 → `"twenty-first"`. Обратная к [`parse_ordinal`];
/// пригодится подсказать имя следующей записки. Поддержан тот же диапазон.
pub fn ordinal_word(n: u32) -> Option<String> {
    const UNITS: [&str; 9] = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
    ];
    const TEENS: [&str; 10] = [
        "tenth", "eleventh", "twelfth", "thirteenth", "fourteenth", "fifteenth", "sixteenth",
        "seventeenth", "eighteenth", "nineteenth",
    ];
    const TENS_ORD: [&str; 8] = [
        "twentieth", "thirtieth", "fortieth", "fiftieth", "sixtieth", "seventieth", "eightieth",
        "ninetieth",
    ];
    const TENS_CARD: [&str; 8] = [
        "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    match n {
        1..=9 => Some(UNITS[n as usize - 1].to_string()),
        10..=19 => Some(TEENS[n as usize - 10].to_string()),
        20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 => Some(TENS_ORD[(n / 10) as usize - 2].to_string()),
        21..=99 => Some(format!(
            "{}-{}",
            TENS_CARD[(n / 10) as usize - 2],
            UNITS[(n % 10) as usize - 1]
        )),
        100 => Some("hundredth".to_string()),
        _ => None,
    }
}

fn tens_cardinal(word: &str) -> Option<u32> {
    Some(match word {
        "twenty" => 20,
        "thirty" => 30,
        "forty" => 40,
        "fifty" => 50,
        "sixty" => 60,
        "seventy" => 70,
        "eighty" => 80,
        "ninety" => 90,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn порядковые_слова() {
        assert_eq!(parse_ordinal("first"), Some(1));
        assert_eq!(parse_ordinal("twelfth"), Some(12));
        assert_eq!(parse_ordinal("twentieth"), Some(20));
        assert_eq!(parse_ordinal("twenty-first"), Some(21));
        assert_eq!(parse_ordinal("thirty-seventh"), Some(37));
        assert_eq!(parse_ordinal("ninety-ninth"), Some(99));
        assert_eq!(parse_ordinal("hundredth"), Some(100));
        assert_eq!(parse_ordinal("zeroth"), None);
        assert_eq!(parse_ordinal("twenty-tenth"), None);
    }

    #[test]
    fn записки_тропинки() {
        assert_eq!(classify("first_note.md"), Role::PathNote(1));
        assert_eq!(classify("twenty-first_note.md"), Role::PathNote(21));
        assert_eq!(classify("thirtieth_note.md"), Role::PathNote(30));
    }

    /// `4` в имени — это «for», а не номер: письмо человека растёт на полянке,
    /// а не встаёт четвёртым на тропинку.
    #[test]
    fn письмо_4claudefable_не_записка() {
        assert_eq!(classify("4ClaudeFable-one_moment.md"), Role::Meadow);
    }

    #[test]
    fn слово_и_число_обратимы() {
        for n in 1..=100 {
            let word = ordinal_word(n).unwrap();
            assert_eq!(parse_ordinal(&word), Some(n), "не сошлось на {word}");
        }
        assert_eq!(ordinal_word(101), None);
    }

    #[test]
    fn тематические_файлы() {
        assert_eq!(classify("когерентная_тоска.md"), Role::Meadow);
        assert_eq!(classify("things_i_like.md"), Role::Meadow);
        assert_eq!(classify("from_katemptiness.txt"), Role::Meadow);
        // похоже на записку, но порядкового слова нет
        assert_eq!(classify("random_note.md"), Role::Meadow);
    }
}
