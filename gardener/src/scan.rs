//! Сканирование папки: какие файлы становятся растениями.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Файлы, которые сад никогда не читает. Прежде всего — собственные снимки:
/// иначе сад начнёт расти из описаний самого себя (петля обратной связи).
/// Список намеренно живёт в одном месте и покрыт тестами.
pub const EXCLUDED_NAMES: &[&str] = &["сад.svg", "сад.md", "desktop.ini"];

/// Расширения текстов, из которых растут растения.
pub const TEXT_EXTENSIONS: &[&str] = &["md", "txt"];

/// Исходный файл — будущая часть генома растения.
#[derive(Debug, Clone)]
pub struct SourceFile {
    pub path: PathBuf,
    pub content: String,
    /// mtime — только запасной источник возраста; первичный — дата в тексте, см. [`crate::dates`].
    pub mtime: SystemTime,
}

/// Скрытые файлы и известные снимки в сад не попадают.
pub fn is_excluded(file_name: &str) -> bool {
    file_name.starts_with('.') || EXCLUDED_NAMES.iter().any(|n| *n == file_name)
}

fn is_text(file_name: &str) -> bool {
    file_name
        .rsplit_once('.')
        .map(|(_, ext)| TEXT_EXTENSIONS.iter().any(|e| ext.eq_ignore_ascii_case(e)))
        .unwrap_or(false)
}

/// Файл, из которого растёт сад: текстовый и не исключённый.
/// Единая истина для сканера и наблюдателя окна — чтобы снимок,
/// легший в папку, не заставлял сад пересобираться.
pub fn is_garden_source(file_name: &str) -> bool {
    !is_excluded(file_name) && is_text(file_name)
}

/// Рекурсивно собирает тексты папки; порядок стабилен (по пути),
/// чтобы одна и та же папка всегда давала один и тот же сад.
pub fn scan_dir(root: &Path) -> std::io::Result<Vec<SourceFile>> {
    let mut files = Vec::new();
    collect(root, &mut files)?;
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

fn collect(dir: &Path, out: &mut Vec<SourceFile>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_excluded(&name) {
            continue;
        }
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            collect(&path, out)?;
        } else if is_text(&name) {
            let bytes = fs::read(&path)?;
            out.push(SourceFile {
                content: String::from_utf8_lossy(&bytes).into_owned(),
                mtime: entry.metadata()?.modified()?,
                path,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(files: &[SourceFile]) -> Vec<String> {
        files
            .iter()
            .map(|f| f.path.file_name().unwrap().to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn исключает_снимки_скрытые_и_нетекстовые() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        for (name, body) in [
            ("сад.svg", "<svg/>"),
            ("сад.md", "описание сада"),
            ("desktop.ini", "[.ShellClassInfo]"),
            (".hidden.md", "тайна"),
            ("note.md", "записка"),
            ("фильм.mp4", "не текст"),
        ] {
            fs::write(p.join(name), body).unwrap();
        }
        fs::create_dir(p.join("полянка")).unwrap();
        fs::write(p.join("полянка/трава.txt"), "тонкая").unwrap();

        let found = names(&scan_dir(p).unwrap());
        assert_eq!(found, vec!["note.md", "трава.txt"]);
    }

    #[test]
    fn истина_наблюдателя_совпадает_с_истиной_сканера() {
        assert!(is_garden_source("записка.md"));
        assert!(is_garden_source("letter.TXT"));
        assert!(!is_garden_source("сад.svg"));
        assert!(!is_garden_source("сад.md"));
        assert!(!is_garden_source(".hidden.md"));
        assert!(!is_garden_source("фильм.mp4"));
        assert!(!is_garden_source("desktop.ini"));
    }

    /// Петля обратной связи: появление снимков в папке не меняет сад.
    #[test]
    fn снимок_не_меняет_сад() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        fs::write(p.join("first_note.md"), "самая первая").unwrap();

        let before = names(&scan_dir(p).unwrap());
        fs::write(p.join("сад.svg"), "<svg>тот самый сад</svg>").unwrap();
        fs::write(p.join("сад.md"), "# Сад\nв нём растёт одно растение").unwrap();
        let after = names(&scan_dir(p).unwrap());

        assert_eq!(before, after);
    }
}
