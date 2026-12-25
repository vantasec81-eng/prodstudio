/**
 * Moteurs de visuels : chacun transforme un visuel en PNG à la taille de sa zone. Un moteur
 * d'images externe s'ajoute ici ; aucun n'est branché, et rien ne part sur le réseau.
 */
import type { Visual, VisualPosition } from "@/types/app";
import { buildSvg, type Palette } from "./visual-svg";

/** Zones, en fractions de l'image. Les centres correspondent à ceux appliqués à l'export. */
export const ZONES: Record<VisualPosition, { x: number; y: number; w: number; h: number }> = {
  left: { x: 0.03, y: 0.12, w: 0.46, h: 0.66 },
  right: { x: 0.51, y: 0.12, w: 0.46, h: 0.66 },
  full: { x: 0.08, y: 0.06, w: 0.84, h: 0.7 },
};

export interface VisualEngine {
  accepts: (visual: Visual) => boolean;
  draw: (canvas: HTMLCanvasElement, visual: Visual, shown?: number) => Promise<void>;
}

function palette(): Palette {
  const theme = getComputedStyle(document.documentElement);
  const color = (name: string) => theme.getPropertyValue(name).trim();
  return {
    background: color("--background"),
    card: color("--card"),
    foreground: color("--foreground"),
    muted: color("--muted-foreground"),
    primary: color("--primary"),
    border: color("--border"),
  };
}

function loadImage(source: string) {
  return new Promise<HTMLImageElement>((resolve, reject) => {
    const image = new Image();
    image.onload = () => resolve(image);
    image.onerror = () => reject(new Error("image de visuel illisible"));
    image.src = source;
  });
}

const svgEngine: VisualEngine = {
  accepts: (visual) => !visual.image,
  draw: async (canvas, visual, shown) => {
    const context = canvas.getContext("2d")!;
    const measure = (text: string, size: number, weight: number) => {
      context.font = `${weight} ${size}px system-ui, -apple-system, sans-serif`;
      return context.measureText(text).width;
    };
    const svg = buildSvg(visual, canvas.width, canvas.height, palette(), measure, shown);
    const image = await loadImage(`data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`);
    context.drawImage(image, 0, 0);
  },
};

/** Image fournie par l'utilisateur (Canva, générateur externe…), ajustée sans être déformée. */
const imageEngine: VisualEngine = {
  accepts: (visual) => Boolean(visual.image),
  draw: async (canvas, visual) => {
    const image = await loadImage(visual.image!);
    const scale = Math.min(canvas.width / image.width, canvas.height / image.height);
    const width = image.width * scale;
    const height = image.height * scale;
    canvas
      .getContext("2d")!
      .drawImage(image, (canvas.width - width) / 2, (canvas.height - height) / 2, width, height);
  },
};

const ENGINES = [svgEngine, imageEngine];

export async function drawVisual(
  visual: Visual,
  videoWidth: number,
  videoHeight: number,
  shown?: number,
) {
  const zone = ZONES[visual.position];
  const canvas = document.createElement("canvas");
  canvas.width = Math.round((videoWidth * zone.w) / 2) * 2;
  canvas.height = Math.round((videoHeight * zone.h) / 2) * 2;
  await ENGINES.find((engine) => engine.accepts(visual))!.draw(canvas, visual, shown);
  return canvas;
}

export async function visualPng(visual: Visual, width: number, height: number, shown?: number) {
  const canvas = await drawVisual(visual, width, height, shown);
  const blob = await new Promise<Blob>((resolve, reject) =>
    canvas.toBlob(
      (result) => (result ? resolve(result) : reject(new Error("image de visuel impossible"))),
      "image/png",
    ),
  );
  return Array.from(new Uint8Array(await blob.arrayBuffer()));
}

/** Réduit une image importée avant de la garder dans le projet. */
export async function importImage(file: File): Promise<string> {
  const url = URL.createObjectURL(file);
  try {
    const image = new Image();
    await new Promise((resolve, reject) => {
      image.onload = resolve;
      image.onerror = () => reject(new Error("ce fichier n'est pas une image lisible"));
      image.src = url;
    });
    const scale = Math.min(1, 1600 / Math.max(image.width, image.height));
    const canvas = document.createElement("canvas");
    canvas.width = Math.round(image.width * scale);
    canvas.height = Math.round(image.height * scale);
    canvas.getContext("2d")!.drawImage(image, 0, 0, canvas.width, canvas.height);
    return canvas.toDataURL("image/png");
  } finally {
    URL.revokeObjectURL(url);
  }
}
