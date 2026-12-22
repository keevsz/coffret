import { useState, type FormEvent } from "react";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";
import { useAutoHello } from "./useAutoHello";

type Options = {
  state: api.AppState;
  afterLock: boolean;
  /** Hay otra cosa a medias: no se debe pedir Windows Hello por sorpresa. */
  paused?: boolean;
  refresh: () => Promise<void>;
};

/** Abrir con Windows Hello o con la contraseña maestra. Lo usan las dos ventanas. */
export function useUnlock({ state, afterLock, paused = false, refresh }: Options) {
  const [master, setMaster, clearMaster] = useSecret();
  const { busy, error, run } = useTask();
  const { enabled, masterDue } = state.hello;
  const canUseHello = enabled && !masterDue;
  const [preferMaster, setPreferMaster] = useState(false);

  function open(method: "master" | "hello") {
    void run(
      async () => {
        if (method === "hello") await api.unlockWithHello();
        else await api.unlock(master);
        clearMaster();
        await refresh();
      },
      // Un fallo de Windows Hello puede hacer que ahora toque la contraseña maestra.
      (failure) => {
        if (method === "hello" && failure.code !== "hello_cancelled") setPreferMaster(true);
        void refresh();
      },
    );
  }

  const askHello = useAutoHello({
    enabled: canUseHello,
    afterLock,
    paused: preferMaster || paused,
    onOpen: () => open("hello"),
  });

  return {
    master,
    setMaster,
    clearMaster,
    busy,
    error,
    askHello,
    canUseHello,
    masterDue: enabled && masterDue,
    useHello: canUseHello && !preferMaster,
    submit(event: FormEvent) {
      event.preventDefault();
      if (master) open("master");
    },
    switchMethod() {
      clearMaster();
      setPreferMaster(!preferMaster);
    },
  };
}

export type Unlock = ReturnType<typeof useUnlock>;
