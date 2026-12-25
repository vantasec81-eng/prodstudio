import { useState } from "react";
import { toast } from "sonner";
import { saveEdit } from "@/services/ipc";
import type { AppError, EditView, Montage } from "@/types/app";

const byStart = <T extends { start: number }>(items: T[]) =>
  [...items].sort((a, b) => a.start - b.start);

const sorted = ({ cuts, titles, visuals, transitions, look }: Montage): Montage => ({
  look,
  cuts: byStart(cuts),
  titles: byStart(titles),
  visuals: byStart(visuals),
  transitions: byStart(transitions),
});

/** Ajoute les éléments proposés depuis la dernière lecture, sans toucher aux décisions prises. */
function merge(current: Montage, view: EditView): Montage {
  const unseen = <T extends { id: string; key: string | null }>(mine: T[], theirs: T[]) =>
    theirs.filter(
      (item) => !mine.some((m) => m.id === item.id || (item.key && m.key === item.key)),
    );
  return sorted({
    look: current.look,
    cuts: [...current.cuts, ...unseen(current.cuts, view.cuts)],
    titles: [...current.titles, ...unseen(current.titles, view.titles)],
    visuals: [...current.visuals, ...unseen(current.visuals, view.visuals)],
    transitions: [...current.transitions, ...unseen(current.transitions, view.transitions)],
  });
}

/** Le montage du cours, enregistré à chaque changement, avec annulation et rétablissement. */
export function useMontage(courseId: string, view: EditView) {
  const [history, setHistory] = useState({
    past: [] as Montage[],
    now: {
      cuts: view.cuts,
      titles: view.titles,
      visuals: view.visuals,
      transitions: view.transitions,
      look: view.look,
    } as Montage,
    next: [] as Montage[],
  });
  const [seen, setSeen] = useState(view);
  if (seen !== view) {
    setSeen(view);
    setHistory((h) => ({ ...h, now: merge(h.now, view) }));
  }

  function commit(state: typeof history) {
    setHistory(state);
    saveEdit(courseId, state.now).catch((reason: AppError) =>
      toast.error("Montage non enregistré", { description: reason.message }),
    );
  }

  const { past, now, next } = history;
  return {
    ...now,
    canUndo: past.length > 0,
    canRedo: next.length > 0,
    set: (change: Partial<Montage>) =>
      commit({ past: [...past, now], now: sorted({ ...now, ...change }), next: [] }),
    undo: () =>
      past.length > 0 &&
      commit({ past: past.slice(0, -1), now: past[past.length - 1], next: [now, ...next] }),
    redo: () =>
      next.length > 0 && commit({ past: [...past, now], now: next[0], next: next.slice(1) }),
  };
}
