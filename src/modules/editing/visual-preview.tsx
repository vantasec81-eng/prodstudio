import { useEffect, useState } from "react";
import type { Visual } from "@/types/app";
import { drawVisual } from "./visual-engine";

/** La même image que celle qui sera incrustée. */
export function VisualImage({
  visual,
  width,
  height,
  className,
  style,
}: {
  visual: Visual;
  width: number;
  height: number;
  className?: string;
  style?: React.CSSProperties;
}) {
  const [source, setSource] = useState<string>();
  // Redessine quand le contenu change, pas quand seul le moment change.
  const content = JSON.stringify([
    visual.kind,
    visual.title,
    visual.columns,
    visual.items,
    visual.position,
  ]);
  useEffect(() => {
    let cancelled = false;
    drawVisual(visual, width, height)
      .then((canvas) => !cancelled && setSource(canvas.toDataURL()))
      .catch(() => !cancelled && setSource(undefined));
    return () => {
      cancelled = true;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps -- `content` résume `visual`
  }, [content, visual.image, width, height]);
  return source ? (
    <img src={source} alt={visual.title} className={className} style={style} />
  ) : null;
}
