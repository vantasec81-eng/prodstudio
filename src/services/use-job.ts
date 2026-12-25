import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { toast } from "sonner";
import type { AppError, JobEvent } from "@/types/app";

/**
 * Suivi d'un traitement long lancé côté Rust. Vit au niveau de l'application : il continue quand on
 * change de page. `messages` doit être stable.
 */
export function useJob<Args extends unknown[]>(
  event: string,
  launch: (courseId: string, ...args: Args) => Promise<void>,
  messages: { done: string; failed: string },
) {
  const [current, setCurrent] = useState<{ courseId: string; progress: number }>();

  useEffect(() => {
    const unlisten = listen<JobEvent>(event, ({ payload }) => {
      if (payload.type === "progress") {
        setCurrent({ courseId: payload.courseId, progress: payload.progress });
        return;
      }
      setCurrent(undefined);
      if (payload.type === "done") toast.success(messages.done);
      else toast.error(messages.failed, { description: payload.message });
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [event, messages]);

  function start(courseId: string, ...args: Args) {
    launch(courseId, ...args).catch((reason: AppError) =>
      toast.error(messages.failed, { description: reason.message }),
    );
  }

  return { current, start };
}

export type JobControls<Args extends unknown[]> = ReturnType<typeof useJob<Args>>;
