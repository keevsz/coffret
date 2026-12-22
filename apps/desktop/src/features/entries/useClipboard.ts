import { useCallback, useRef, useState } from "react";
import { useToast } from "../../components/Toast";
import * as api from "../../lib/api";

export type Clipboard = { field: api.CopyField; endsAt: number; seconds: number };

export function useClipboard() {
  const toast = useToast();
  const [clipboard, setClipboard] = useState<Clipboard | null>(null);
  const running = useRef(false);

  const copy = useCallback(
    async (id: number, field: api.CopyField) => {
      if (running.current) return false;
      running.current = true;
      try {
        const { clearsInSeconds } = await api.copyField(id, field);
        setClipboard({ field, seconds: clearsInSeconds, endsAt: Date.now() + clearsInSeconds * 1000 });
        return true;
      } catch (error) {
        const { code, message } = api.toApiError(error);
        if (code !== "locked") toast(message, "error");
        return false;
      } finally {
        running.current = false;
      }
    },
    [toast],
  );

  const expire = useCallback(() => setClipboard(null), []);
  return { clipboard, copy, expire };
}
