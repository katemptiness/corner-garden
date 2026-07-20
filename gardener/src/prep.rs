//! Подготовка текста к метрикам генома.
//!
//! Перед вычислением `rhythm` и `voice` снимается markdown-разметка;
//! код-блоки и цитаты исключаются целиком: ритм записки — это ритм рамки,
//! голос — голос записавшей (архитектура §4.3, решение из писем 02–03).

/// Предложение рамки: длина в символах и его знаки на конце.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sentence {
    pub chars: usize,
    pub question: bool,
    pub exclaim: bool,
}

/// Снимает разметку: выбрасывает код-блоки и цитаты, у остального
/// убирает маркеры (заголовки, эмфазу, ссылки), оставляя слова.
pub fn strip_markdown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_fence = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence || trimmed.starts_with('>') {
            continue;
        }
        // горизонтальная линейка — не текст
        if !trimmed.is_empty() && trimmed.chars().all(|c| c == '-' || c == '*' || c == '_') {
            continue;
        }
        let line = trimmed.trim_start_matches('#').trim_start();
        let line = line
            .trim_start_matches(|c| c == '-' || c == '*' || c == '+')
            .trim_start();
        out.push_str(&strip_inline(line));
        out.push('\n');
    }
    out
}

/// Убирает строчную разметку: эмфазу, бэктики, ссылки `[текст](url)` → `текст`.
fn strip_inline(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '*' | '_' | '`' | '[' | ']' => {}
            '(' => {
                // ссылка: скобка сразу после ] уже потеряна, поэтому смотрим на url-подобное
                let rest: String = chars.clone().collect();
                if let Some(end) = rest.find(')') {
                    if rest[..end].starts_with("http") {
                        for _ in 0..=end {
                            chars.next();
                        }
                        continue;
                    }
                }
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

/// Режет очищенный текст на предложения по `.` `!` `?` `…`
/// (серия знаков — один конец: «правда же?!» — и вопрос, и восклицание).
pub fn sentences(clean_text: &str) -> Vec<Sentence> {
    let mut result = Vec::new();
    let mut chars_count = 0usize;
    let mut question = false;
    let mut exclaim = false;
    let mut in_terminal = false;

    for c in clean_text.chars() {
        let is_terminal = matches!(c, '.' | '!' | '?' | '…');
        if is_terminal {
            in_terminal = true;
            question |= c == '?';
            exclaim |= c == '!';
            continue;
        }
        if in_terminal {
            // конец серии знаков — предложение закрылось
            if chars_count > 0 {
                result.push(Sentence { chars: chars_count, question, exclaim });
            }
            chars_count = 0;
            question = false;
            exclaim = false;
            in_terminal = false;
        }
        if !c.is_whitespace() {
            chars_count += 1;
        }
    }
    if chars_count > 0 {
        result.push(Sentence { chars: chars_count, question, exclaim });
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn код_и_цитаты_исключаются() {
        let text = "Своя строка.\n\n> чужой голос\n\n```\nlet x = 1;\n```\n\nИ ещё своя.";
        let clean = strip_markdown(text);
        assert!(clean.contains("Своя строка"));
        assert!(clean.contains("И ещё своя"));
        assert!(!clean.contains("чужой голос"));
        assert!(!clean.contains("let x"));
    }

    #[test]
    fn маркеры_снимаются_слова_остаются() {
        let clean = strip_markdown("# Заголовок\n\n*курсив* и `код` и [ссылка](https://example.com) тут\n---");
        assert!(clean.contains("Заголовок"));
        assert!(clean.contains("курсив и код и ссылка тут"));
        assert!(!clean.contains('#'));
        assert!(!clean.contains("https"));
    }

    #[test]
    fn предложения_и_их_голос() {
        let s = sentences("Ровная фраза. Правда же?! Да! А это — длинная, с многоточием…");
        assert_eq!(s.len(), 4);
        assert!(s[1].question && s[1].exclaim);
        assert!(!s[2].question && s[2].exclaim);
        assert!(!s[3].question && !s[3].exclaim);
    }

    #[test]
    fn пробелы_не_считаются_длиной() {
        let s = sentences("раз два три.");
        assert_eq!(s[0].chars, "раздватри".chars().count());
    }
}
