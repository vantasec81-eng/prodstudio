/** Bande d'un sous-titre, de la largeur de la vidéo. Texte vide : bande transparente. */
export async function subtitlePng(text: string, videoWidth: number, videoHeight: number) {
  await document.fonts.ready;
  const theme = getComputedStyle(document.documentElement);
  const color = (name: string) => theme.getPropertyValue(name).trim();
  const size = Math.round(videoHeight * 0.038);
  const padding = Math.round(size * 0.4);
  const line = Math.round(size * 1.3);
  const canvas = document.createElement("canvas");
  // Toutes les bandes ont la même taille : FFmpeg les lit comme une seule suite d'images.
  canvas.width = videoWidth;
  canvas.height = 3 * line + 2 * padding;
  const context = canvas.getContext("2d")!;
  context.font = `500 ${size}px "Inter Variable", system-ui`;

  // Centré un peu à gauche : la webcam occupe le bas à droite.
  const centre = videoWidth * 0.4;
  const maxWidth = videoWidth * 0.66;
  const lines: string[] = [];
  for (const word of text.split(/\s+/).filter(Boolean)) {
    const joined = lines.length ? `${lines[lines.length - 1]} ${word}` : word;
    if (lines.length && context.measureText(joined).width <= maxWidth) {
      lines[lines.length - 1] = joined;
    } else lines.push(word);
  }
  const shown = lines.slice(0, 3);
  shown.forEach((content, i) => {
    const width = Math.min(context.measureText(content).width, maxWidth) + 2 * padding;
    const top = canvas.height - padding - (shown.length - i) * line;
    context.globalAlpha = 0.85;
    context.fillStyle = color("--background");
    context.fillRect(centre - width / 2, top, width, line);
    context.globalAlpha = 1;
    context.fillStyle = color("--foreground");
    context.textAlign = "center";
    context.textBaseline = "middle";
    context.fillText(content, centre, top + line / 2, maxWidth);
  });

  const blob = await new Promise<Blob>((resolve, reject) =>
    canvas.toBlob(
      (result) => (result ? resolve(result) : reject(new Error("image de sous-titre impossible"))),
      "image/png",
    ),
  );
  return Array.from(new Uint8Array(await blob.arrayBuffer()));
}

/** Bande d'un sous-titre animé : gros, en capitales, le mot prononcé en orange. */
export async function captionPng(text: string, active: number, width: number, height: number) {
  await document.fonts.ready;
  const theme = getComputedStyle(document.documentElement);
  const color = (name: string) => theme.getPropertyValue(name).trim();
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = Math.round(Math.min(width, height) * 0.3);
  const context = canvas.getContext("2d")!;
  const words = text.toLocaleUpperCase("fr-FR").split(/\s+/).filter(Boolean);
  const font = (size: number) => `800 ${size}px "Inter Variable", system-ui`;
  let size = Math.round(Math.min(width, height) * 0.085);
  context.font = font(size);
  // Trois mots au plus, sur une ligne : la taille diminue s'ils sont longs.
  const total = context.measureText(words.join(" ")).width;
  if (total > width * 0.9) size = Math.floor((size * width * 0.9) / total);
  context.font = font(size);
  context.textBaseline = "middle";
  context.lineJoin = "round";
  context.lineWidth = size * 0.2;
  context.strokeStyle = color("--background");
  const space = context.measureText(" ").width;
  let x = (width - context.measureText(words.join(" ")).width) / 2;
  words.forEach((word, i) => {
    context.strokeText(word, x, canvas.height / 2);
    context.fillStyle = color(i === active ? "--primary" : "--foreground");
    context.fillText(word, x, canvas.height / 2);
    x += context.measureText(word).width + space;
  });
  const blob = await new Promise<Blob>((resolve, reject) =>
    canvas.toBlob(
      (result) => (result ? resolve(result) : reject(new Error("image de sous-titre impossible"))),
      "image/png",
    ),
  );
  return Array.from(new Uint8Array(await blob.arrayBuffer()));
}
