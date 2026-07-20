//! Рост: интерпретация L-систем, turtle → векторные пути.
//!
//! Интерпретация целиком здесь, в движке; фронтенд получает готовые пути,
//! аннотированные порядком рождения (порядок в векторах — и есть порядок
//! рождения, плюс явные `parent`), и умеет анимировать прорастание,
//! ничего не зная о грамматиках.
//!
//! Система координат растения: корень в (0, 0), рост вверх — в минус по y.

use crate::genome::PlantGenome;
use crate::rng::Rng;
use crate::species::Species;

/// Сегмент стебля. Индекс в `PlantShape::segments` — порядок рождения.
#[derive(Debug, Clone)]
pub struct Segment {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    /// Толщина — от основательности, сужается к веткам.
    pub width: f64,
    /// Глубина ветвления (сколько `[` на стеке).
    pub depth: u32,
    /// Сегмент, из которого этот вырос; `None` — у корневого.
    pub parent: Option<usize>,
}

/// Что выросло на конце ветки.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeafKind {
    Leaf,
    Bloom,
    /// Голова подсолнуха — всегда смотрит туда, куда сад будет расти.
    SunHead,
}

/// Лист или цветок на конце ветки.
#[derive(Debug, Clone)]
pub struct Leaf {
    pub x: f64,
    pub y: f64,
    /// Направление ветки в этой точке, радианы.
    pub angle: f64,
    pub size: f64,
    pub kind: LeafKind,
    /// Вытянутость листа, ≥ 1.
    pub aspect: f64,
    pub parent: Option<usize>,
}

/// Готовое растение: пути + метаданные, дальше только рендер и анимация.
#[derive(Debug, Clone, Default)]
pub struct PlantShape {
    pub segments: Vec<Segment>,
    pub leaves: Vec<Leaf>,
}

impl PlantShape {
    /// Габариты: (min_x, min_y, max_x, max_y); у пустого растения — нули.
    pub fn bounds(&self) -> (f64, f64, f64, f64) {
        let mut b = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for s in &self.segments {
            b.0 = b.0.min(s.x1).min(s.x2);
            b.1 = b.1.min(s.y1).min(s.y2);
            b.2 = b.2.max(s.x1).max(s.x2);
            b.3 = b.3.max(s.y1).max(s.y2);
        }
        b
    }
}

/// Предохранитель от взрывного роста грамматики: длиннее строку не растим.
const MAX_EXPANSION: usize = 20_000;

/// Число итераций L-системы: рост записки тянет грамматику от min к max.
pub fn iterations(species: &Species, genome: &PlantGenome) -> u32 {
    let span = (species.max_iterations - species.min_iterations) as f64;
    species.min_iterations + (genome.stature * span).round() as u32
}

/// Разворачивает аксиому по правилам; варианты правил выбирает seed генома.
pub fn expand(species: &Species, genome: &PlantGenome, rng: &mut Rng) -> String {
    let mut current = species.axiom.clone();
    for _ in 0..iterations(species, genome) {
        let mut next = String::with_capacity(current.len() * 4);
        for c in current.chars() {
            match species.rules.get(c.to_string().as_str()) {
                Some(alternatives) => next.push_str(rng.pick(alternatives)),
                None => next.push(c),
            }
            if next.len() > MAX_EXPANSION {
                return next;
            }
        }
        current = next;
    }
    current
}

struct TurtleState {
    x: f64,
    y: f64,
    /// Радианы; 0 — вверх (в минус по y).
    heading: f64,
    depth: u32,
    parent: Option<usize>,
}

/// Turtle-интерпретация развёрнутой строки в пути растения.
///
/// Толщина стебля — от `maturity`, дрожание углов — от `rhythm`,
/// вытянутость листьев — от вопросов, цветение — от восклицаний.
pub fn interpret(expansion: &str, species: &Species, genome: &PlantGenome, rng: &mut Rng) -> PlantShape {
    let base_angle = species.angle.to_radians();
    let base_width = (1.0 + 2.5 * genome.maturity) * species.width_factor;
    let mut shape = PlantShape::default();
    let mut state = TurtleState { x: 0.0, y: 0.0, heading: 0.0, depth: 0, parent: None };
    let mut stack: Vec<TurtleState> = Vec::new();

    for c in expansion.chars() {
        match c {
            'F' => {
                // лёгкое дрожание даже у ровного ритма — живые линии, не чертёж
                let sway = base_angle * 0.15 * (0.2 + genome.rhythm) * rng.range(-1.0, 1.0);
                state.heading += sway;
                let (dx, dy) = polar(state.heading, species.step);
                let width = (base_width * 0.72f64.powi(state.depth as i32)).max(0.5);
                shape.segments.push(Segment {
                    x1: state.x,
                    y1: state.y,
                    x2: state.x + dx,
                    y2: state.y + dy,
                    width,
                    depth: state.depth,
                    parent: state.parent,
                });
                state.x += dx;
                state.y += dy;
                state.parent = Some(shape.segments.len() - 1);
            }
            '+' | '-' => {
                let sign = if c == '+' { 1.0 } else { -1.0 };
                let jitter = 1.0 + genome.rhythm * rng.range(-0.6, 0.6);
                state.heading += sign * base_angle * jitter;
            }
            '[' => {
                stack.push(TurtleState { ..state });
                state.depth += 1;
            }
            ']' => {
                if let Some(saved) = stack.pop() {
                    state = saved;
                }
            }
            // L — лист (при громком голосе может расцвести),
            // B — всегда цветок, S — голова подсолнуха
            'L' | 'B' | 'S' => {
                let kind = match c {
                    'S' => LeafKind::SunHead,
                    'B' => LeafKind::Bloom,
                    _ if rng.unit() < genome.voice.exclaim => LeafKind::Bloom,
                    _ => LeafKind::Leaf,
                };
                let size_range = if kind == LeafKind::SunHead { (1.3, 1.6) } else { (0.45, 0.7) };
                shape.leaves.push(Leaf {
                    x: state.x,
                    y: state.y,
                    angle: state.heading,
                    size: species.step * rng.range(size_range.0, size_range.1),
                    kind,
                    aspect: 1.4 + 2.0 * genome.voice.question,
                    parent: state.parent,
                });
            }
            _ => {}
        }
    }
    shape
}

/// Полный рост: геном → развёртка → пути. Единственная точка входа для рендера.
pub fn grow(species: &Species, genome: &PlantGenome) -> PlantShape {
    let mut rng = Rng::from_seed(&genome.seed);
    let expansion = expand(species, genome, &mut rng);
    interpret(&expansion, species, genome, &mut rng)
}

/// Смещение точки: heading 0 — вверх, положительный угол — по часовой.
fn polar(heading: f64, dist: f64) -> (f64, f64) {
    (dist * heading.sin(), -dist * heading.cos())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dates::Date;
    use crate::genome::{plant_genome, BirthSource};
    use crate::species::all_species;

    fn demo_genome(content: &str) -> PlantGenome {
        let d = Date { year: 2026, month: 3, day: 1 };
        plant_genome(content, d, BirthSource::Text, d, d)
    }

    #[test]
    fn ветвление_и_родители() {
        let species = Species {
            name: "тест".into(),
            axiom: "F[+F][-F]".into(),
            angle: 20.0,
            min_iterations: 0,
            max_iterations: 0,
            step: 10.0,
            width_factor: 1.0,
            rules: Default::default(),
        };
        let genome = demo_genome("ровный текст. ровный текст.");
        let shape = grow(&species, &genome);
        assert_eq!(shape.segments.len(), 3);
        // обе ветки растут из первого сегмента
        assert_eq!(shape.segments[0].parent, None);
        assert_eq!(shape.segments[1].parent, Some(0));
        assert_eq!(shape.segments[2].parent, Some(0));
        // и начинаются в его вершине
        let top = (shape.segments[0].x2, shape.segments[0].y2);
        assert_eq!((shape.segments[1].x1, shape.segments[1].y1), top);
        assert_eq!((shape.segments[2].x1, shape.segments[2].y1), top);
        // глубина внутри скобок больше
        assert_eq!(shape.segments[0].depth, 0);
        assert_eq!(shape.segments[1].depth, 1);
    }

    #[test]
    fn рост_детерминирован() {
        let species = &all_species()[0];
        let genome = demo_genome("одна и та же записка растёт одинаково. всегда. правда же?");
        let a = grow(species, &genome);
        let b = grow(species, &genome);
        assert_eq!(a.segments.len(), b.segments.len());
        for (s1, s2) in a.segments.iter().zip(&b.segments) {
            assert_eq!((s1.x2, s1.y2, s1.width), (s2.x2, s2.y2, s2.width));
        }
    }

    #[test]
    fn разные_тексты_разные_растения() {
        let species = &all_species()[0];
        let a = grow(species, &demo_genome("первая записка, довольно спокойная и ровная."));
        let b = grow(species, &demo_genome("вторая! совсем другая! рваная! короткая!"));
        let differs = a.segments.len() != b.segments.len()
            || a.segments.iter().zip(&b.segments).any(|(s1, s2)| s1.x2 != s2.x2);
        assert!(differs);
    }

    #[test]
    fn длинный_текст_выше_короткого() {
        let species = &all_species()[0];
        let short = grow(species, &demo_genome("коротко."));
        let long_text = "довольно длинное предложение про сад и его обитателей. ".repeat(60);
        let long = grow(species, &demo_genome(&long_text));
        let height = |s: &PlantShape| -s.bounds().1;
        assert!(height(&long) > height(&short));
    }
}
