/** Dessine un titre : la même image sert à l'aperçu et à la vidéo exportée. */
export function drawTitle(text: string, videoWidth: number, videoHeight: number) {
  const theme = getComputedStyle(document.documentElement);
  const color = (name: string) => theme.getPropertyValue(name).trim();
  const size = Math.round(videoHeight * 0.045);
  const padding = Math.round(size * 0.6);
  const bar = Math.round(size * 0.22);
  const font = `600 ${size}px "Inter Variable", system-ui`;
  const canvas = document.createElement("canvas");
  const context = canvas.getContext("2d")!;
  context.font = font;

  // La webcam occupe le bas à droite : le titre reste dans les deux tiers gauches.
  const maxWidth = videoWidth * 0.62;
  const lines: string[] = [];
  for (const word of text.split(/\s+/).filter(Boolean)) {
    const line = lines.length ? `${lines[lines.length - 1]} ${word}` : word;
    if (lines.length && context.measureText(line).width <= maxWidth) lines[lines.length - 1] = line;
    else lines.push(word);
  }
  const widest = Math.max(1, ...lines.map((line) => context.measureText(line).width));
  canvas.width = Math.ceil(Math.min(widest, maxWidth) + 2 * padding + bar);
  canvas.height = Math.ceil(lines.length * size * 1.3 + 2 * padding);

  context.globalAlpha = 0.9;
  context.fillStyle = color("--background");
  context.fillRect(0, 0, canvas.width, canvas.height);
  context.globalAlpha = 1;
  context.fillStyle = color("--primary");
  context.fillRect(0, 0, bar, canvas.height);
  context.font = font;
  context.textBaseline = "middle";
  context.fillStyle = color("--foreground");
  lines.forEach((line, i) =>
    context.fillText(line, bar + padding, padding + size * 1.3 * (i + 0.5), maxWidth),
  );
  return canvas;
}

export async function titlePng(text: string, width: number, height: number): Promise<number[]> {
  await document.fonts.ready;
  const blob = await new Promise<Blob>((resolve, reject) =>
    drawTitle(text, width, height).toBlob(
      (result) => (result ? resolve(result) : reject(new Error("image de titre impossible"))),
      "image/png",
    ),
  );
  return Array.from(new Uint8Array(await blob.arrayBuffer()));
}
