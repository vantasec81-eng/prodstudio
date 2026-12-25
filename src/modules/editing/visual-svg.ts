/** Dessine un visuel en SVG à partir de sa description. Aucun texte n'est ajouté à ceux fournis. */
import type { VisualSpec } from "@/types/app";

export interface Palette {
  background: string;
  card: string;
  foreground: string;
  muted: string;
  primary: string;
  border: string;
}

export type Measure = (text: string, size: number, weight: number) => number;

/** Tracés au trait, dans un carré de 24. */
const ICONS: Record<string, string> = {
  idea: "M9 18h6M10 21h4M12 3a6 6 0 0 0-4 10.5c.7.7 1 1.5 1 2.5h6c0-1 .3-1.8 1-2.500A6 6 0 0 0 12 3Z",
  terminal: "M3 5h18v14H3zM7 9l3 3-3 3M13 15h4",
  file: "M6 3h8l4 4v14H6zM14 3v4h4",
  folder: "M3 6h6l2 2h10v11H3z",
  user: "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8ZM4 21c1-4 4-6 8-6s7 2 8 6",
  lock: "M6 11h12v9H6zM9 11V8a3 3 0 0 1 6 0v3",
  gear: "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM12 3v3M12 18v3M3 12h3M18 12h3M5.600 5.600l2.100 2.100M16.300 16.300l2.100 2.100M5.600 18.400l2.100-2.100M16.300 7.700l2.100-2.100",
  check: "M5 12l5 5 9-10",
  warning: "M12 4 2 20h20zM12 10v4M12 17v.010",
  cloud: "M7 18a4 4 0 0 1 0-8 6 6 0 0 1 11.500 1.500A3.300 3.300 0 0 1 18 18z",
  database: "M5 6c0-4 14-4 14 0s-14 4-14 0v12c0 4 14 4 14 0V6M5 12c0 4 14 4 14 0",
  clock: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM12 7v5l3 2",
  code: "M9 8l-4 4 4 4M15 8l4 4-4 4",
};

const escape = (text: string) => text.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

export function buildSvg(
  spec: VisualSpec,
  width: number,
  height: number,
  palette: Palette,
  measure: Measure,
  /** Nombre d'éléments visibles (apparition progressive) ; tous par défaut. */
  shown = spec.items.length,
): string {
  const unit = Math.min(width / 16, height / 10);
  const pad = unit * 0.6;
  const parts: string[] = [];

  const rect = (x: number, y: number, w: number, h: number, fill: string, stroke = "none") =>
    parts.push(
      `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${unit * 0.25}" fill="${fill}" stroke="${stroke}" stroke-width="${unit * 0.06}"/>`,
    );
  const line = (x1: number, y1: number, x2: number, y2: number) =>
    parts.push(
      `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="${palette.primary}" stroke-width="${unit * 0.1}" stroke-linecap="round"/>`,
    );
  const arrow = (x: number, y: number, size: number) =>
    parts.push(
      `<path d="M${x - size} ${y - size}L${x} ${y}L${x + size} ${y - size}" fill="none" stroke="${palette.primary}" stroke-width="${unit * 0.1}" stroke-linecap="round" stroke-linejoin="round"/>`,
    );
  const icon = (name: string, x: number, y: number, size: number) => {
    if (!ICONS[name]) return;
    parts.push(
      `<path transform="translate(${x} ${y}) scale(${size / 24})" d="${ICONS[name]}" fill="none" stroke="${palette.primary}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`,
    );
  };

  /** Texte coupé en lignes et réduit jusqu'à tenir dans sa case. */
  function text(
    content: string,
    box: { x: number; y: number; w: number; h: number },
    size: number,
    options: { weight?: number; color?: string; centre?: boolean } = {},
  ) {
    const { weight = 500, color = palette.foreground, centre = true } = options;
    if (!content.trim()) return;
    let lines: string[] = [];
    let current = size;
    for (; current > size * 0.4; current *= 0.92) {
      lines = [];
      for (const word of content.split(/\s+/).filter(Boolean)) {
        const joined = lines.length ? `${lines[lines.length - 1]} ${word}` : word;
        if (lines.length && measure(joined, current, weight) <= box.w) {
          lines[lines.length - 1] = joined;
        } else lines.push(word);
      }
      const fits = lines.every((l) => measure(l, current, weight) <= box.w);
      if (fits && lines.length * current * 1.2 <= box.h) break;
    }
    const top = box.y + (box.h - lines.length * current * 1.2) / 2;
    lines.forEach((content, i) => {
      const x = centre ? box.x + box.w / 2 : box.x;
      parts.push(
        `<text x="${x}" y="${top + current * 1.2 * i + current * 0.92}" font-family="system-ui, -apple-system, sans-serif" font-size="${current}" font-weight="${weight}" fill="${color}" text-anchor="${centre ? "middle" : "start"}">${escape(content)}</text>`,
      );
    });
  }

  /** Case avec icône, libellé et précision, empilés. */
  function node(
    item: VisualSpec["items"][number],
    x: number,
    y: number,
    w: number,
    h: number,
    accent = false,
  ) {
    rect(x, y, w, h, palette.card, accent ? palette.primary : palette.border);
    const inner = w - pad;
    const hasIcon = Boolean(ICONS[item.icon]) && h > unit * 2.4;
    const size = hasIcon ? Math.min(unit * 1.1, h * 0.28) : 0;
    if (hasIcon) icon(item.icon, x + w / 2 - size / 2, y + h * 0.1, size);
    const top = y + (hasIcon ? h * 0.1 + size : h * 0.08);
    const rest = y + h - h * 0.08 - top;
    const share = item.detail.trim() ? 0.52 : 1;
    text(item.label, { x: x + pad / 2, y: top, w: inner, h: rest * share }, unit * 0.68, {
      weight: 700,
    });
    text(
      item.detail,
      { x: x + pad / 2, y: top + rest * share, w: inner, h: rest * (1 - share) },
      unit * 0.5,
      { color: palette.muted },
    );
  }

  /** Dessine l'élément `index`, masqué tant que son tour n'est pas venu. */
  const step = (index: number, draw: () => void) => {
    parts.push(`<g opacity="${index < shown ? 1 : 0}">`);
    draw();
    parts.push("</g>");
  };
  // Le dernier apparu est mis en évidence.
  const newest = (index: number) => shown < spec.items.length && index === shown - 1;

  rect(0, 0, width, height, palette.background, palette.border);
  const headline = height * 0.17;
  parts.push(
    `<rect x="${pad}" y="${pad}" width="${unit * 0.18}" height="${headline - pad}" fill="${palette.primary}"/>`,
  );
  text(spec.title, { x: pad * 2, y: pad, w: width - 3 * pad, h: headline - pad }, unit * 0.9, {
    weight: 700,
    centre: false,
  });
  const area = {
    x: pad,
    y: headline + pad / 2,
    w: width - 2 * pad,
    h: height - headline - pad * 1.5,
  };
  const items = spec.items;
  const count = items.length;

  if (spec.kind === "flow") {
    const gap = Math.min(unit * 0.7, area.h / (count * 3));
    const h = (area.h - gap * (count - 1)) / count;
    items.forEach((item, i) =>
      step(i, () => {
        const y = area.y + i * (h + gap);
        rect(area.x, y, area.w, h, palette.card, newest(i) ? palette.primary : palette.border);
        const mark = Math.min(h * 0.6, unit);
        if (ICONS[item.icon]) icon(item.icon, area.x + pad / 2, y + (h - mark) / 2, mark);
        else
          text(String(i + 1), { x: area.x + pad / 2, y, w: mark, h }, mark * 0.8, {
            weight: 700,
            color: palette.primary,
          });
        const left = area.x + pad + mark;
        const w = area.x + area.w - left - pad / 2;
        const share = item.detail.trim() ? 0.58 : 1;
        text(item.label, { x: left, y, w, h: h * share }, unit * 0.68, {
          weight: 700,
          centre: false,
        });
        text(
          item.detail,
          { x: left, y: y + h * share - h * 0.06, w, h: h * (1 - share) },
          unit * 0.5,
          {
            centre: false,
            color: palette.muted,
          },
        );
        // La flèche arrive avec la case qu'elle désigne.
        if (i > 0) {
          const x = area.x + pad / 2 + mark / 2;
          line(x, y - gap, x, y);
          arrow(x, y, gap * 0.35);
        }
      }),
    );
  } else if (spec.kind === "tree") {
    const [root, ...branches] = items;
    const h = area.h * (branches.length ? 0.38 : 1);
    step(0, () => node(root, area.x + area.w * 0.2, area.y, area.w * 0.6, h, true));
    if (branches.length) {
      const columns = Math.min(3, branches.length);
      const rows = Math.ceil(branches.length / columns);
      const gap = pad / 2;
      const top = area.y + h + area.h * 0.14;
      const bh = (area.y + area.h - top - gap * (rows - 1)) / rows;
      const bw = (area.w - gap * (columns - 1)) / columns;
      const middle = area.y + h + area.h * 0.07;
      // Les liaisons ne vont que jusqu'aux branches déjà apparues.
      const linked = Math.min(columns, shown - 1);
      if (linked > 0) {
        const centre = area.x + area.w / 2;
        const last = area.x + bw / 2 + (linked - 1) * (bw + gap);
        line(centre, area.y + h, centre, middle);
        line(area.x + bw / 2, middle, linked === columns ? last : Math.max(centre, last), middle);
      }
      for (let i = 0; i < linked; i++) {
        const x = area.x + bw / 2 + i * (bw + gap);
        line(x, middle, x, top);
      }
      branches.forEach((item, i) =>
        step(i + 1, () =>
          node(
            item,
            area.x + (i % columns) * (bw + gap),
            top + Math.floor(i / columns) * (bh + gap),
            bw,
            bh,
            newest(i + 1),
          ),
        ),
      );
    }
  } else if (spec.kind === "timeline") {
    const h = area.h / count;
    const x = area.x + unit * 0.4;
    if (shown > 1) line(x, area.y + h / 2, x, area.y + (Math.min(shown, count) - 0.5) * h);
    items.forEach((item, i) =>
      step(i, () => {
        const y = area.y + i * h;
        parts.push(
          `<circle cx="${x}" cy="${y + h / 2}" r="${unit * 0.22}" fill="${palette.primary}"/>`,
        );
        const left = x + unit * 0.8;
        const w = area.x + area.w - left;
        const share = item.detail.trim() ? 0.55 : 1;
        text(item.label, { x: left, y, w, h: h * share }, unit * 0.68, {
          weight: 700,
          centre: false,
        });
        text(
          item.detail,
          { x: left, y: y + h * share - h * 0.05, w, h: h * (1 - share) },
          unit * 0.5,
          {
            centre: false,
            color: palette.muted,
          },
        );
      }),
    );
  } else if (spec.kind === "comparison") {
    const gap = pad;
    const w = (area.w - gap) / 2;
    const head = area.h * 0.17;
    [0, 1].forEach((column) => {
      const x = area.x + column * (w + gap);
      rect(x, area.y, w, head, column === 0 ? palette.card : palette.primary, palette.primary);
      text(
        spec.columns[column] ?? "",
        { x: x + pad / 2, y: area.y, w: w - pad, h: head },
        unit * 0.7,
        {
          weight: 700,
          color: column === 0 ? palette.foreground : palette.background,
        },
      );
      const rows = items.filter((item) => (item.column === 0 ? 0 : 1) === column);
      const h = (area.h - head - (pad / 2) * rows.length) / Math.max(1, rows.length);
      rows.forEach((item, i) => {
        const index = items.indexOf(item);
        const y = area.y + head + pad / 2 + i * (h + pad / 2);
        step(index, () => node(item, x, y, w, h, newest(index)));
      });
    });
  } else {
    const columns = count <= 3 ? count : Math.ceil(count / 2);
    const rows = Math.ceil(count / columns);
    const gap = pad / 2;
    const w = (area.w - gap * (columns - 1)) / columns;
    const h = (area.h - gap * (rows - 1)) / rows;
    items.forEach((item, i) =>
      step(i, () =>
        node(
          item,
          area.x + (i % columns) * (w + gap),
          area.y + Math.floor(i / columns) * (h + gap),
          w,
          h,
          newest(i),
        ),
      ),
    );
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}">${parts.join("")}</svg>`;
}
