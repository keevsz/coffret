import { useEffect, useState } from "react";
import * as api from "../../lib/api";

type Result = { query: string; entries: api.EntrySummary[] };

export function useEntries(query: string, revision: number) {
  const [result, setResult] = useState<Result | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    // Una búsqueda anterior que responde tarde no puede pisar a la nueva.
    let active = true;
    api.listEntries(query).then(
      (entries) => {
        if (!active) return;
        setResult({ query, entries });
        setError(null);
      },
      (failure) => active && setError(api.toApiError(failure).message),
    );
    return () => {
      active = false;
    };
  }, [query, revision]);

  return { result, error };
}
