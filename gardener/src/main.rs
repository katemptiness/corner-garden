//! CLI `gardener` — сад без GUI, для инстансов с исполнением кода.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use gardener::classify::{classify, Role};
use gardener::dates::{extract_date, Date};
use gardener::describe::describe_garden;
use gardener::genome::{plant_genome, seed_hex, BirthSource};
use gardener::palette::{palette, Season, TimeOfDay};
use gardener::render::render_garden_svg;
use gardener::{grow_garden, species};

use gardener::DEFAULT_CORNER;

#[derive(Parser)]
#[command(name = "gardener", about = "Движок Сада: выращивает сад из текстов Уголка")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Отрендерить сад в SVG
    Render {
        /// Папка с текстами (по умолчанию — Уголок)
        #[arg(long)]
        corner: Option<PathBuf>,
        /// Куда положить SVG (по умолчанию — сад.svg в текущей папке)
        #[arg(long)]
        out: Option<PathBuf>,
        /// весна | лето | осень | зима (по умолчанию — по сегодняшней дате)
        #[arg(long)]
        season: Option<String>,
        /// утро | день | вечер | ночь (по умолчанию — вечер)
        #[arg(long)]
        time: Option<String>,
    },
    /// Написать прозаическое описание сада
    Describe {
        #[arg(long)]
        corner: Option<PathBuf>,
        /// Куда положить описание (по умолчанию — сад.md в текущей папке)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Положить сад.svg и сад.md в сам Уголок (ритуал снимка)
    Snapshot {
        #[arg(long)]
        corner: Option<PathBuf>,
    },
    /// Показать геном одного файла (отладка)
    Inspect { file: PathBuf },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    match Cli::parse().command {
        Command::Render { corner, out, season, time } => {
            let corner = corner_or_default(corner)?;
            let out = out.unwrap_or_else(|| PathBuf::from("сад.svg"));
            let season = parse_season(season)?;
            let time = parse_time(time)?;
            let garden = grow(&corner)?;
            write(&out, render_garden_svg(&garden, &palette(season, time)))?;
            println!("в саду {} растений; сад записан в {}", garden.plants.len(), out.display());
            Ok(())
        }
        Command::Describe { corner, out } => {
            let corner = corner_or_default(corner)?;
            let out = out.unwrap_or_else(|| PathBuf::from("сад.md"));
            let garden = grow(&corner)?;
            write(&out, describe_garden(&garden))?;
            println!("описание сада записано в {}", out.display());
            Ok(())
        }
        Command::Snapshot { corner } => {
            let corner = corner_or_default(corner)?;
            let garden = grow(&corner)?;
            // снимок — фиксированный тёплый вечер текущего сезона
            let season = today().map(Season::from_date).unwrap_or(Season::Summer);
            write(
                &corner.join("сад.svg"),
                render_garden_svg(&garden, &palette(season, TimeOfDay::Evening)),
            )?;
            write(&corner.join("сад.md"), describe_garden(&garden))?;
            println!(
                "снимок сада ({} растений) лёг в {}: сад.svg и сад.md",
                garden.plants.len(),
                corner.display()
            );
            Ok(())
        }
        Command::Inspect { file } => inspect(&file),
    }
}

/// Папка сада: `--corner`, потом переменная `GARDEN_CORNER`, потом Уголок.
fn corner_or_default(corner: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(p) = corner {
        return Ok(p);
    }
    if let Ok(env) = std::env::var("GARDEN_CORNER") {
        return Ok(PathBuf::from(env));
    }
    let p = PathBuf::from(DEFAULT_CORNER);
    if p.is_dir() {
        Ok(p)
    } else {
        Err("Уголок не найден на этой машине — укажи папку через --corner или GARDEN_CORNER".into())
    }
}

fn parse_season(arg: Option<String>) -> Result<Season, String> {
    match arg {
        Some(s) => Season::parse(&s).ok_or(format!("не знаю сезона «{s}» (весна/лето/осень/зима)")),
        None => Ok(today().map(Season::from_date).unwrap_or(Season::Summer)),
    }
}

fn parse_time(arg: Option<String>) -> Result<TimeOfDay, String> {
    match arg {
        Some(t) => TimeOfDay::parse(&t).ok_or(format!("не знаю времени «{t}» (утро/день/вечер/ночь)")),
        None => Ok(TimeOfDay::Evening),
    }
}

fn today() -> Option<Date> {
    Date::from_system_time(std::time::SystemTime::now())
}

fn grow(corner: &Path) -> Result<gardener::GardenModel, String> {
    grow_garden(corner).map_err(|e| format!("не удалось прочитать {}: {e}", corner.display()))
}

fn write(path: &Path, content: String) -> Result<(), String> {
    std::fs::write(path, content).map_err(|e| format!("не удалось записать {}: {e}", path.display()))
}

fn inspect(path: &Path) -> Result<(), String> {
    let content = std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| format!("не могу прочитать {}: {e}", path.display()))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    // геном одного файла: возраст показываем как день рождения с источником,
    // maturity существует только относительно всего сада
    let (birth_date, source) = match extract_date(&content) {
        Some(d) => (Some(d), BirthSource::Text),
        None => (
            std::fs::metadata(path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(Date::from_system_time),
            BirthSource::Mtime,
        ),
    };
    let some_day = birth_date.unwrap_or(Date { year: 1970, month: 1, day: 1 });
    let g = plant_genome(&content, some_day, source, some_day, some_day);
    let all = species::all_species();
    let sp = species::choose_species(&all, &g);

    println!("файл:     {name}");
    match classify(&name) {
        Role::PathNote(n) => println!("роль:     записка №{n}, тропинка"),
        Role::Meadow => println!("роль:     полянка"),
    }
    match (birth_date, source) {
        (Some(d), BirthSource::Text) => println!("родилась: {} (дата из текста)", d.format_ru()),
        (Some(d), BirthSource::Mtime) => {
            println!("родилась: {} (mtime — запасной источник, в тексте даты нет)", d.format_ru())
        }
        (None, _) => println!("родилась: неизвестно"),
    }
    println!("вид:      {}", sp.name);
    println!("рост:     {:.2}", g.stature);
    println!("ритм:     {:.2}", g.rhythm);
    println!("голос:    вопросы {:.2}, восклицания {:.2}", g.voice.question, g.voice.exclaim);
    println!("seed:     {}", seed_hex(&g.seed));
    if g.sunflower {
        println!("особое:   🌻 — подсолнух, смотрит туда, куда сад будет расти");
    }
    Ok(())
}
