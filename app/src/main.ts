// Окно сада. Тишина — принцип: никаких панелей, настроек, счётчиков.
// Всё, что здесь есть: сад, прогулка, чтение, прорастание, снимок.

declare global {
  interface Window {
    __TAURI__: {
      core: { invoke: (cmd: string, args?: Record<string, unknown>) => Promise<unknown> };
      event: { listen: (name: string, cb: () => void) => Promise<() => void> };
    };
  }
}

const invoke = window.__TAURI__.core.invoke;
const listen = window.__TAURI__.event.listen;

const stage = document.getElementById("stage")!;
const garden = document.getElementById("garden")!;
const reader = document.getElementById("reader")!;
const note = document.getElementById("note")!;
const toast = document.getElementById("toast")!;

// ---------- время суток по системным часам ----------

function timeBucket(): string {
  const h = new Date().getHours();
  if (h >= 6 && h < 11) return "утро";
  if (h >= 11 && h < 17) return "день";
  if (h >= 17 && h < 22) return "вечер";
  return "ночь";
}
let currentBucket = timeBucket();

// ---------- сад ----------

function plantFiles(root: ParentNode): Set<string> {
  const s = new Set<string>();
  root.querySelectorAll("g.plant").forEach((g) => {
    const f = g.getAttribute("data-file");
    if (f) s.add(f);
  });
  return s;
}

/// Окно бывает шире сада — тогда небо и земля продолжаются фоном,
/// чтобы справа была не пустота, а место, где сад ещё вырастет.
function syncBackdrop(layer: HTMLElement) {
  const stops = layer.querySelectorAll<SVGStopElement>("#sky stop");
  const ground = layer.querySelector<SVGRectElement>("#ground");
  if (stops.length < 2 || !ground) return;
  const top = stops[0].getAttribute("stop-color");
  const bottom = stops[1].getAttribute("stop-color");
  const soil = ground.getAttribute("fill");
  // небо — тот же градиент, что в SVG (на всю высоту);
  // земля ложится поверх нижних 34.8% (горизонт сада: 300 из 460)
  const b = document.body.style;
  b.backgroundImage = `linear-gradient(${soil}, ${soil}), linear-gradient(to bottom, ${top}, ${bottom})`;
  b.backgroundSize = "100% 34.8%, 100% 100%";
  b.backgroundPosition = "bottom, top";
  b.backgroundRepeat = "no-repeat";
}

async function loadGarden(kind: "first" | "time" | "change") {
  const svg = (await invoke("garden_svg", { time: currentBucket })) as string;
  const before = plantFiles(garden);

  const layer = document.createElement("div");
  layer.className = "layer";
  layer.innerHTML = svg;
  syncBackdrop(layer);

  const old = garden.querySelector(".layer");
  garden.appendChild(layer);
  if (kind === "first") {
    layer.style.opacity = "0";
    requestAnimationFrame(() => (layer.style.opacity = "1"));
  } else if (old) {
    // мягкий переход: новый слой проявляется поверх старого
    layer.style.opacity = "0";
    requestAnimationFrame(() => (layer.style.opacity = "1"));
    setTimeout(() => old.remove(), 1600);
  }
  if (old && kind !== "change") setTimeout(() => old.remove(), 1600);

  if (kind === "change") {
    // новое растение? — прорастить на глазах
    const after = plantFiles(layer);
    for (const f of after) {
      if (!before.has(f)) {
        const g = layer.querySelector(`g.plant[data-file="${CSS.escape(f)}"]`);
        if (g) germinate(g as SVGGElement);
      }
    }
  }
}

// ---------- прорастание ----------
// Порядок <path> в группе — порядок рождения сегментов L-системы:
// растение выводится на глазах ровно так, как оно выведено движком.

function germinate(g: SVGGElement) {
  const paths = Array.from(g.querySelectorAll<SVGPathElement>("path"));
  const leaves = Array.from(g.querySelectorAll<SVGGraphicsElement>("ellipse, circle"));
  const perSegment = Math.max(18, Math.min(60, 2600 / (paths.length + 1)));

  paths.forEach((p, i) => {
    const len = p.getTotalLength();
    p.style.strokeDasharray = `${len}`;
    p.style.strokeDashoffset = `${len}`;
    p.animate(
      [{ strokeDashoffset: `${len}` }, { strokeDashoffset: "0" }],
      { duration: perSegment * 3, delay: i * perSegment, easing: "ease-out", fill: "both" }
    ).onfinish = () => {
      p.style.strokeDasharray = "";
      p.style.strokeDashoffset = "";
    };
  });

  const stemTime = paths.length * perSegment;
  leaves.forEach((l, i) => {
    l.style.transformBox = "fill-box";
    l.style.transformOrigin = "center";
    l.animate(
      [
        { opacity: "0", transform: "scale(0)" },
        { opacity: "1", transform: "scale(1)" },
      ],
      {
        duration: 420,
        delay: stemTime * 0.55 + i * 46,
        easing: "cubic-bezier(0.2, 0.8, 0.3, 1.15)",
        fill: "backwards",
      }
    );
  });
}

// ---------- прогулка: панорамирование вдоль тропинки ----------

let panning = false;
let panStartX = 0;
let panStartScroll = 0;

stage.addEventListener("pointerdown", (e) => {
  panning = true;
  panStartX = e.clientX;
  panStartScroll = stage.scrollLeft;
});
stage.addEventListener("pointermove", (e) => {
  if (!panning) return;
  stage.scrollLeft = panStartScroll - (e.clientX - panStartX);
});
const endPan = () => (panning = false);
stage.addEventListener("pointerup", endPan);
stage.addEventListener("pointerleave", endPan);
stage.addEventListener(
  "wheel",
  (e) => {
    stage.scrollLeft += e.deltaX + e.deltaY;
    e.preventDefault();
  },
  { passive: false }
);

// ---------- чтение ----------

function mdToHtml(md: string): string {
  const esc = (s: string) =>
    s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  const lines = md.split("\n");
  const out: string[] = [];
  let inCode = false;
  let para: string[] = [];
  const flush = () => {
    if (para.length) {
      out.push(`<p>${inline(para.join(" "))}</p>`);
      para = [];
    }
  };
  const inline = (s: string) =>
    esc(s)
      .replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
      .replace(/\*(.+?)\*/g, "<em>$1</em>")
      .replace(/`(.+?)`/g, "<code>$1</code>")
      .replace(/\[(.+?)\]\((.+?)\)/g, "$1");
  for (const line of lines) {
    const t = line.trim();
    if (t.startsWith("```") || t.startsWith("~~~")) {
      flush();
      inCode = !inCode;
      out.push(inCode ? "<pre>" : "</pre>");
      continue;
    }
    if (inCode) {
      out.push(esc(line));
      continue;
    }
    const h = t.match(/^(#{1,4})\s+(.*)$/);
    if (h) {
      flush();
      out.push(`<h${h[1].length}>${inline(h[2])}</h${h[1].length}>`);
    } else if (t.startsWith(">")) {
      flush();
      out.push(`<blockquote>${inline(t.replace(/^>\s?/, ""))}</blockquote>`);
    } else if (/^[-*_]{3,}$/.test(t)) {
      flush();
      out.push("<hr/>");
    } else if (t === "") {
      flush();
    } else {
      para.push(t);
    }
  }
  flush();
  return out.join("\n");
}

async function openNote(file: string) {
  try {
    const text = (await invoke("read_note", { file })) as string;
    note.innerHTML = mdToHtml(text);
    reader.hidden = false;
    requestAnimationFrame(() => reader.classList.add("open"));
    note.scrollTop = 0;
  } catch {
    /* тишина: не смогли — не шумим */
  }
}

function closeNote() {
  reader.classList.remove("open");
  setTimeout(() => (reader.hidden = true), 350);
}

garden.addEventListener("click", (e) => {
  if (dragDistance(e) > 6) return; // это была прогулка, не клик
  const g = (e.target as Element).closest("g.plant");
  const f = g?.getAttribute("data-file");
  if (f) openNote(f);
});
reader.addEventListener("click", (e) => {
  if (e.target === reader) closeNote();
});
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !reader.hidden) closeNote();
});

function dragDistance(e: MouseEvent): number {
  return Math.abs(e.clientX - panStartX);
}

// ---------- ритуал снимка: долгое нажатие на землю ----------

let holdTimer: number | undefined;

garden.addEventListener("pointerdown", (e) => {
  const el = e.target as Element;
  if (el.id !== "ground") return;
  garden.classList.add("holding");
  holdTimer = window.setTimeout(async () => {
    garden.classList.remove("holding");
    try {
      const msg = (await invoke("snapshot")) as string;
      quietToast(msg);
    } catch {
      /* тишина */
    }
  }, 1200);
});
const cancelHold = () => {
  garden.classList.remove("holding");
  if (holdTimer) clearTimeout(holdTimer);
};
garden.addEventListener("pointerup", cancelHold);
garden.addEventListener("pointermove", (e) => {
  if (panning && Math.abs(e.clientX - panStartX) > 6) cancelHold();
});

function quietToast(text: string) {
  toast.textContent = text;
  toast.hidden = false;
  toast.classList.add("show");
  setTimeout(() => {
    toast.classList.remove("show");
    setTimeout(() => (toast.hidden = true), 600);
  }, 2600);
}

// ---------- жизнь ----------

loadGarden("first");
listen("garden-changed", () => loadGarden("change"));
setInterval(() => {
  const b = timeBucket();
  if (b !== currentBucket) {
    currentBucket = b;
    loadGarden("time");
  }
}, 60_000);

export {};
