//! Рендер: композиция сада в SVG.
//!
//! Лента-панорама с низким горизонтом и большим небом; три театральных
//! плана: ближний (тропинка и записки), средний (полянки, мельче и мягче),
//! дальний (силуэты у горизонта). Порядок `<path>` внутри группы растения —
//! порядок рождения сегментов: окно оживит прорастание, раскрывая их по очереди.

use crate::grow::LeafKind;
use crate::layout::{layout, Layout};
use crate::palette::Palette;
use crate::rng::Rng;
use crate::{GardenModel, Plant};

pub const HEIGHT: f64 = 460.0;
const HORIZON_Y: f64 = 300.0;
/// Передний край ленты — базовая линия глубины 0.
const FRONT_Y: f64 = 448.0;

/// Глубина ленты → вертикаль экрана.
fn ground_y(depth: f64) -> f64 {
    FRONT_Y - depth * (FRONT_Y - (HORIZON_Y + 10.0))
}

/// Композиция всего сада в один SVG.
pub fn render_garden_svg(model: &GardenModel, palette: &Palette) -> String {
    let l = layout(model);
    let width = l.width.max(640.0);

    // растения пишутся от горизонта к переднему краю: глубокое — раньше
    let mut order: Vec<usize> = (0..model.plants.len()).collect();
    order.sort_by(|&a, &b| {
        l.placements[b]
            .depth
            .total_cmp(&l.placements[a].depth)
            .then(l.placements[a].x.total_cmp(&l.placements[b].x))
    });
    let mut plants_svg = String::new();
    for i in order {
        plants_svg.push_str(&plant_svg(&model.plants[i], l.placements[i], palette));
    }

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width:.0} {HEIGHT:.0}">
<defs>
  <linearGradient id="sky" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="{sky_top}"/>
    <stop offset="1" stop-color="{sky_bottom}"/>
  </linearGradient>
</defs>
<rect width="{width:.0}" height="{HEIGHT:.0}" fill="url(#sky)"/>
{hills}<rect id="ground" y="{HORIZON_Y:.0}" width="{width:.0}" height="{ground_h:.0}" fill="{ground}"/>
<line x1="0" y1="{HORIZON_Y:.0}" x2="{width:.0}" y2="{HORIZON_Y:.0}" stroke="{ground_line}" stroke-width="1.1" opacity="0.55"/>
{path}{plants_svg}</svg>
"#,
        hills = hills_svg(model, width, palette),
        path = path_svg(&l, palette),
        ground_h = HEIGHT - HORIZON_Y,
        sky_top = palette.sky_top,
        sky_bottom = palette.sky_bottom,
        ground = palette.ground,
        ground_line = palette.ground_line,
    )
}

/// Дальний план: мягкая кромка сада у горизонта.
/// Форма выводится из seed первой записки — кромка не ёрзает от новых файлов.
fn hills_svg(model: &GardenModel, width: f64, palette: &Palette) -> String {
    let Some(first) = model.plants.first() else {
        return String::new();
    };
    let mut rng = Rng::from_seed_lane(&first.genome.seed, 3);
    let mut out = String::new();
    for (rise, opacity) in [(26.0, 0.38), (14.0, 0.55)] {
        let mut d = format!("M0 {HORIZON_Y:.0} ");
        let mut x = 0.0;
        let mut y = HORIZON_Y - rng.range(2.0, rise);
        while x < width {
            let nx = x + rng.range(90.0, 200.0);
            let ny = HORIZON_Y - rng.range(2.0, rise);
            d.push_str(&format!("Q{:.1} {:.1} {:.1} {:.1} ", x + (nx - x) / 2.0, y, nx, ny));
            x = nx;
            y = ny;
        }
        d.push_str(&format!("L{width:.0} {HORIZON_Y:.0} Z"));
        out.push_str(&format!(
            r#"<path d="{d}" fill="{}" opacity="{opacity}"/>
"#,
            palette.silhouette
        ));
    }
    out
}

/// Тропинка: входит слева, петляет между записками и уходит за правый
/// край — туда, где сад ещё будет расти.
fn path_svg(l: &Layout, palette: &Palette) -> String {
    if l.path_nodes.is_empty() {
        return String::new();
    }
    let right_edge = l.width.max(640.0) + 20.0;
    let pts: Vec<(f64, f64)> = std::iter::once((0.0, l.path_nodes[0].1))
        .chain(l.path_nodes.iter().copied())
        .chain(std::iter::once((right_edge, l.path_nodes.last().unwrap().1)))
        .map(|(x, d)| (x, ground_y(d) + 6.0))
        .collect();

    // мягкая кривая: квадратичные дуги через середины отрезков
    let mut d = format!("M{:.1} {:.1} ", pts[0].0, pts[0].1);
    for w in pts.windows(2) {
        let (ax, ay) = w[0];
        let (bx, by) = w[1];
        d.push_str(&format!("Q{ax:.1} {ay:.1} {:.1} {:.1} ", (ax + bx) / 2.0, (ay + by) / 2.0));
    }
    let (lx, ly) = *pts.last().unwrap();
    d.push_str(&format!("L{lx:.1} {ly:.1}"));
    format!(
        r#"<path d="{d}" fill="none" stroke="{}" stroke-width="13" stroke-linecap="round" opacity="0.6"/>
"#,
        palette.path
    )
}

/// Одно растение на своём месте ленты.
fn plant_svg(plant: &Plant, place: crate::layout::Placement, palette: &Palette) -> String {
    let scale = place.scale;
    let opacity = 1.0 - 0.28 * place.depth;

    let mut body = String::new();
    for s in &plant.shape.segments {
        body.push_str(&format!(
            r#"  <path d="M{:.2} {:.2} L{:.2} {:.2}" stroke-width="{:.2}"/>
"#,
            s.x1 * scale,
            s.y1 * scale,
            s.x2 * scale,
            s.y2 * scale,
            (s.width * scale).max(0.55),
        ));
    }
    let mut foliage = String::new();
    for leaf in &plant.shape.leaves {
        let (px, py) = (leaf.x * scale, leaf.y * scale);
        let r = (leaf.size * scale).max(1.2);
        match leaf.kind {
            LeafKind::SunHead => foliage.push_str(&sun_head(px, py, r, palette)),
            LeafKind::Bloom => foliage.push_str(&format!(
                r#"  <circle cx="{px:.2}" cy="{py:.2}" r="{:.2}" fill="{}" opacity="0.9"/>
"#,
                r * 0.75,
                palette.bloom
            )),
            LeafKind::Leaf => foliage.push_str(&format!(
                r#"  <ellipse cx="0" cy="{:.2}" rx="{:.2}" ry="{:.2}" fill="{}" opacity="0.85" transform="translate({px:.2} {py:.2}) rotate({:.1})"/>
"#,
                -r * 0.6,
                (r * 0.62) / leaf.aspect.max(1.0),
                r * 0.62,
                palette.leaf,
                leaf.angle.to_degrees(),
            )),
        }
    }

    // внутренняя группа sway инертна в статичном снимке; окно оживляет её CSS-ом:
    // амплитуда ветра — от ритма записки, период — от её seed
    let mut wind_rng = Rng::from_seed_lane(&plant.genome.seed, 1);
    format!(
        r#"<g class="plant" data-file="{file}" data-species="{species}" data-role="{role}" data-rhythm="{rhythm:.2}" transform="translate({x:.2} {y:.2})" stroke="{stem}" stroke-linecap="round" fill="none" opacity="{opacity:.2}">
<g class="sway" style="--amp:{amp:.2}deg;--dur:{dur:.1}s">
{body}{foliage}</g>
</g>
"#,
        file = escape(&plant.file_name),
        species = escape(&plant.species_name),
        role = plant.role_slug(),
        rhythm = plant.genome.rhythm,
        amp = 0.4 + 1.7 * plant.genome.rhythm,
        dur = wind_rng.range(4.5, 8.5),
        x = place.x,
        y = ground_y(place.depth),
        stem = palette.stem,
    )
}

/// Голова подсолнуха: венец лепестков и сердцевина, взгляд — вправо,
/// туда, куда сад будет расти.
fn sun_head(cx: f64, cy: f64, r: f64, palette: &Palette) -> String {
    let mut out = String::new();
    let petals = 12;
    for i in 0..petals {
        let a = (i as f64 / petals as f64) * std::f64::consts::TAU;
        let (px, py) = (cx + a.cos() * r * 0.62, cy + a.sin() * r * 0.62);
        out.push_str(&format!(
            r#"  <ellipse cx="0" cy="0" rx="{:.2}" ry="{:.2}" fill="{}" opacity="0.95" transform="translate({px:.2} {py:.2}) rotate({:.1})"/>
"#,
            r * 0.42,
            r * 0.2,
            palette.sun_petal,
            a.to_degrees(),
        ));
    }
    // сердцевина смещена вправо — взгляд в сторону роста сада
    out.push_str(&format!(
        r#"  <circle cx="{:.2}" cy="{cy:.2}" r="{:.2}" fill="{}" stroke="none"/>
"#,
        cx + r * 0.14,
        r * 0.4,
        palette.sun_core
    ));
    out
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use crate::grow_garden;
    use crate::palette::{palette, Season, TimeOfDay};
    use std::fs;

    #[test]
    fn сад_рендерится_детерминированно() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        fs::write(p.join("first_note.md"), "# Первая\n\n1 марта 2026.\n\nРовный текст. Совсем ровный.").unwrap();
        fs::write(p.join("полянка.md"), "# Мысль\n\n2 марта 2026.\n\nА это вопрос? И восклицание!").unwrap();

        let колор = palette(Season::Summer, TimeOfDay::Evening);
        let a = super::render_garden_svg(&grow_garden(p).unwrap(), &колор);
        let b = super::render_garden_svg(&grow_garden(p).unwrap(), &колор);
        assert_eq!(a, b);
        assert_eq!(a.matches("class=\"plant\"").count(), 2);
        assert!(a.contains("data-role=\"path-note\""));
        assert!(a.contains("data-role=\"meadow\""));
    }

    #[test]
    fn подсолнух_с_головой() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        fs::write(p.join("first_note.md"), "1 марта 2026.\n\nЗаписка.").unwrap();
        fs::write(p.join("солнце.md"), "2 марта 2026.\n\nЗдесь 🌻 живёт.").unwrap();

        let svg = super::render_garden_svg(
            &grow_garden(p).unwrap(),
            &palette(Season::Summer, TimeOfDay::Evening),
        );
        assert!(svg.contains("data-species=\"подсолнух\""));
    }
}
