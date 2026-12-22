import type { Transition } from "motion/react";

// Todas las animaciones salen de aquí, para que la aplicación se mueva igual en todas partes.
// No usar `mode="popLayout"` ni `AnimateView`: insertan estilos que la CSP bloquea.

/** Algo que se desplaza: la marca de la lista, el plazo elegido, la rueda. */
export const slide: Transition = { type: "spring", visualDuration: 0.3, bounce: 0.18 };

/** Algo que aparece. Salir es más rápido que entrar. */
export const enter: Transition = { duration: 0.22, ease: [0.2, 0.8, 0.2, 1] };
export const leave: Transition = { duration: 0.14, ease: [0.4, 0, 1, 1] };

export const rise = {
  initial: { opacity: 0, y: 8 },
  animate: { opacity: 1, y: 0, transition: enter },
};
