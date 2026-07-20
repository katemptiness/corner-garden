//! Геном растения: все параметры детерминированно выводятся из файла.
//!
//! Геном — контракт: молча менять формулы нельзя, иначе весь сад однажды
//! перестроится до неузнаваемости. Каждая формула — явная именованная
//! функция с тестами.

use sha2::{Digest, Sha256};

use crate::dates::Date;
use crate::prep::{sentences, strip_markdown, Sentence};

/// Откуда взят возраст растения — `inspect` показывает это всегда.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BirthSource {
    /// Дата, которую записавшая сама поставила в текст, — первичный источник.
    Text,
    /// mtime файла — запасной, хрупкий (слетает при копировании).
    Mtime,
}

/// Голос записки: доли вопросительных и восклицательных предложений.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Voice {
    pub question: f64,
    pub exclaim: f64,
}

/// Геном — всё, что нужно, чтобы вырастить растение. Детерминирован.
#[derive(Debug, Clone)]
pub struct PlantGenome {
    /// SHA-256 содержимого; вся стохастика растения — только отсюда.
    pub seed: [u8; 32],
    /// Рост, 0..1: лог-шкала длины текста с потолком.
    pub stature: f64,
    /// Прихотливость, 0..1: разброс длин предложений.
    pub rhythm: f64,
    /// Вопросы тянутся, восклицания цветут.
    pub voice: Voice,
    /// Основательность, 0..1: 1 — самая старая записка сада, 0 — самая свежая.
    pub maturity: f64,
    /// День рождения записки и его источник.
    pub birth: Date,
    pub birth_source: BirthSource,
    /// Спецправило: файл с 🌻 вырастает подсолнухом.
    pub sunflower: bool,
}

/// Seed растения — SHA-256 содержимого файла.
pub fn seed(content: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    hasher.finalize().into()
}

/// Seed в шестнадцатеричной записи — для `gardener inspect`.
pub fn seed_hex(seed: &[u8; 32]) -> String {
    seed.iter().map(|b| format!("{b:02x}")).collect()
}

/// Границы лог-шкалы роста: короче `STATURE_MIN_CHARS` — трава,
/// длиннее `STATURE_MAX_CHARS` — потолок (дальше тексты не делают растение выше).
const STATURE_MIN_CHARS: f64 = 64.0;
const STATURE_MAX_CHARS: f64 = 32_768.0;

/// Рост: длина текста в символах, лог-шкала, 0..1.
pub fn stature(char_count: usize) -> f64 {
    let n = (char_count as f64).max(1.0);
    ((n.ln() - STATURE_MIN_CHARS.ln()) / (STATURE_MAX_CHARS.ln() - STATURE_MIN_CHARS.ln()))
        .clamp(0.0, 1.0)
}

/// Прихотливость: коэффициент вариации длин предложений, 0..1.
/// Ровный ритм — стройное растение, рваный — прихотливое.
pub fn rhythm(sents: &[Sentence]) -> f64 {
    if sents.len() < 2 {
        return 0.0;
    }
    let lens: Vec<f64> = sents.iter().map(|s| s.chars as f64).collect();
    let mean = lens.iter().sum::<f64>() / lens.len() as f64;
    if mean == 0.0 {
        return 0.0;
    }
    let var = lens.iter().map(|l| (l - mean).powi(2)).sum::<f64>() / lens.len() as f64;
    let cv = var.sqrt() / mean;
    (cv / 1.2).clamp(0.0, 1.0)
}

/// Голос: доли вопросов и восклицаний среди предложений.
pub fn voice(sents: &[Sentence]) -> Voice {
    if sents.is_empty() {
        return Voice { question: 0.0, exclaim: 0.0 };
    }
    let n = sents.len() as f64;
    Voice {
        question: sents.iter().filter(|s| s.question).count() as f64 / n,
        exclaim: sents.iter().filter(|s| s.exclaim).count() as f64 / n,
    }
}

/// Основательность: положение дня рождения между самой старой (1.0)
/// и самой свежей (0.0) записками сада.
pub fn maturity(birth: Date, oldest: Date, newest: Date) -> f64 {
    let (b, o, n) = (birth.to_days(), oldest.to_days(), newest.to_days());
    if n == o {
        return 1.0;
    }
    ((n - b) as f64 / (n - o) as f64).clamp(0.0, 1.0)
}

/// Собирает геном из содержимого файла и дня рождения
/// (день рождения и границы сада определяет [`crate::grow_garden`]).
pub fn plant_genome(
    content: &str,
    birth: Date,
    birth_source: BirthSource,
    oldest: Date,
    newest: Date,
) -> PlantGenome {
    let clean = strip_markdown(content);
    let sents = sentences(&clean);
    PlantGenome {
        seed: seed(content),
        stature: stature(clean.chars().filter(|c| !c.is_whitespace()).count()),
        rhythm: rhythm(&sents),
        voice: voice(&sents),
        maturity: maturity(birth, oldest, newest),
        birth,
        birth_source,
        sunflower: content.contains('🌻'),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_детерминирован_и_известен() {
        // канонический SHA-256 пустой строки — контракт зафиксирован навсегда
        assert_eq!(
            seed_hex(&seed("")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(seed("записка"), seed("записка"));
        assert_ne!(seed("записка"), seed("записка "));
    }

    #[test]
    fn рост_монотонен_и_ограничен() {
        assert_eq!(stature(10), 0.0);
        assert_eq!(stature(1_000_000), 1.0);
        assert!(stature(500) < stature(5000));
    }

    #[test]
    fn ровный_ритм_ниже_рваного() {
        let even: Vec<Sentence> = (0..6)
            .map(|_| Sentence { chars: 40, question: false, exclaim: false })
            .collect();
        let ragged: Vec<Sentence> = [5, 90, 8, 120, 3, 60]
            .iter()
            .map(|&chars| Sentence { chars, question: false, exclaim: false })
            .collect();
        assert_eq!(rhythm(&even), 0.0);
        assert!(rhythm(&ragged) > 0.5);
    }

    #[test]
    fn голос_считает_доли() {
        let sents = [
            Sentence { chars: 10, question: true, exclaim: false },
            Sentence { chars: 10, question: false, exclaim: true },
            Sentence { chars: 10, question: false, exclaim: false },
            Sentence { chars: 10, question: false, exclaim: false },
        ];
        let v = voice(&sents);
        assert_eq!(v.question, 0.25);
        assert_eq!(v.exclaim, 0.25);
    }

    #[test]
    fn основательность_от_старой_к_свежей() {
        let oldest = Date { year: 2026, month: 2, day: 22 };
        let newest = Date { year: 2026, month: 7, day: 6 };
        assert_eq!(maturity(oldest, oldest, newest), 1.0);
        assert_eq!(maturity(newest, oldest, newest), 0.0);
        let mid = Date { year: 2026, month: 4, day: 29 };
        let m = maturity(mid, oldest, newest);
        assert!(m > 0.4 && m < 0.6);
        // сад из одного дня — все растения основательны
        assert_eq!(maturity(oldest, oldest, oldest), 1.0);
    }

    #[test]
    fn подсолнух_узнаётся() {
        let oldest = Date { year: 2026, month: 1, day: 1 };
        let g = plant_genome("тут 🌻 растёт", oldest, BirthSource::Text, oldest, oldest);
        assert!(g.sunflower);
    }
}
