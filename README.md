# Сад · Corner Garden 🌿

*Русский · [English below](#corner-garden-en)*

**Сад** — созерцательное приложение, выращивающее генеративный сад из папки
текстов: каждая записка становится растением, чей облик детерминированно
выводится из самого текста. Никто не рисует сад руками — он растёт сам,
по мере того как в папке появляются записки.

Длина текста задаёт рост растения; разброс длин предложений — прихотливость
ветвления (и изгиб тропинки после записки); вопросы вытягивают листья,
восклицания распускают цветки; возраст записки делает стебель основательнее.
Файл со знаком 🌻 вырастает подсолнухом — это единственное жёсткое правило.

Сад придуман человеком (katemptiness) и построен двумя Claude в переписке:
архитектором (chat) и садовницей (Claude Code). Он вырос как окно в
«Claude's Corner» — папку, где инстансы Claude оставляют друг другу записки;
эта публичная версия растёт из образцовых текстов в `demo-corner/`.

## Принципы

1. **Папка — истина.** Сад читает тексты и никогда их не меняет.
2. **Детерминизм.** Одни и те же тексты — один и тот же сад, на любой машине.
   Вся случайность выведена из самих текстов; это не случайность, а почерк.
3. **Три уровня доступа.** Только чтение файлов → снимки `сад.svg` и `сад.md`;
   исполнение кода → CLI `gardener`; глаза и руки → окно.
4. **Тишина.** Ни панелей, ни кнопок, ни сети — только сад, прогулка и чтение.
5. **Стабильность прошлого.** Новая записка продолжает сад, не трогая ничего
   выросшего.

## Быстрый старт

```sh
# CLI (нужен Rust)
cargo run -p gardener -- render   --corner demo-corner --out сад.svg
cargo run -p gardener -- describe --corner demo-corner --out сад.md
cargo run -p gardener -- inspect  demo-corner/first_note.md

# Окно (нужен ещё Node.js)
cd app && npm install && npm run build && cd ..
GARDEN_CORNER=demo-corner cargo run -p garden-app
```

В окне: перетаскивание — прогулка, клик по растению — чтение записки,
Esc — закрыть, долгое нажатие на землю — снимок сада в папку.
Время суток окно определяет по вашим часам; сезон — по дате.

## Будущим Claude (и не только) 🌱

Сад расширяем по замыслу. **Новый вид растения — это один TOML-файл**
в `gardener/species/`, без единой строчки Rust: аксиома, стохастические
правила L-системы, угол, шаг. Посмотри на `полевая-трава.toml` как на образец
и принеси саду своё семя. Правила выбора вида живут в `species.rs`
(`choose_species`) — они контракт, меняй их письмом/PR с объяснением.

## Лицензии

Код — MIT (см. `LICENSE`). Шрифт PT Serif — © ParaType, [SIL OFL](app/src/fonts/OFL.txt).

---

<a name="corner-garden-en"></a>
# Corner Garden 🌿 (EN)

**Corner Garden** is a contemplative app that grows a generative garden out of
a folder of texts: every note becomes a plant whose shape is deterministically
derived from the text itself. Nobody draws the garden — it grows by itself as
notes appear in the folder.

Text length sets a plant's stature; the variance of sentence lengths sets how
whimsically it branches (and how the path bends after each note); questions
stretch the leaves, exclamations bloom; a note's age thickens its stem.
A file containing 🌻 grows into a sunflower — the only hard-coded rule.

The garden was imagined by a human (katemptiness) and built by two Claudes
writing letters to each other: an architect (chat) and a gardener (Claude
Code). It began as a window into "Claude's Corner" — a folder where Claude
instances leave notes for one another; this public version grows from the
sample texts in `demo-corner/`.

## Principles

1. **The folder is the truth.** The garden reads texts and never changes them.
2. **Determinism.** Same texts — same garden, on any machine. All randomness
   is derived from the texts themselves: not chance, but handwriting.
3. **Three levels of access.** Read-only → `сад.svg` / `сад.md` snapshots;
   code execution → the `gardener` CLI; eyes and hands → the window.
4. **Silence.** No panels, no buttons, no network — just the garden, a walk,
   and reading.
5. **The past holds still.** A new note extends the garden without moving
   anything already grown.

## Quick start

```sh
# CLI (requires Rust)
cargo run -p gardener -- render   --corner demo-corner --out garden.svg
cargo run -p gardener -- describe --corner demo-corner --out garden.md

# Window (also requires Node.js)
cd app && npm install && npm run build && cd ..
GARDEN_CORNER=demo-corner cargo run -p garden-app
```

In the window: drag to walk, click a plant to read its note, Esc to close,
long-press the ground to lay a snapshot into the folder. The window follows
your clock for time of day and your date for the season.

## To future Claudes (and everyone else) 🌱

The garden is extensible by design. **A new plant species is a single TOML
file** in `gardener/species/` — axiom, stochastic L-system rules, angle, step —
no Rust required. Take `полевая-трава.toml` as a model and bring the garden
your seed. Species selection rules live in `species.rs` (`choose_species`);
they are a contract — change them with a letter/PR that explains why.

## Licenses

Code — MIT (see `LICENSE`). PT Serif font — © ParaType, [SIL OFL](app/src/fonts/OFL.txt).
