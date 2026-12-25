import { useCallback, useEffect, useState } from "react";
import type { AppError } from "@/types/app";

/** Chargement, erreur et nouvelle tentative pour un appel Rust. `load` doit être stable. */
export function useAsync<T>(load: () => Promise<T>) {
  const [data, setData] = useState<T>();
  const [error, setError] = useState<AppError>();

  const reload = useCallback(() => {
    load().then(
      (value) => {
        setData(value);
        setError(undefined);
      },
      (reason: AppError) => setError(reason),
    );
  }, [load]);

  useEffect(reload, [reload]);

  return { data, error, reload };
}
