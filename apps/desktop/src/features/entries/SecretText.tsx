import { motion } from "motion/react";
import { enter } from "../../lib/motion";

const STEP = 0.016;
const LONGEST = 0.3; // una contraseña larga no debe tardar más en leerse

const kind = (char: string) =>
  /\p{N}/u.test(char) ? "secret-digit" : /\p{L}/u.test(char) ? "secret-letter" : "secret-symbol";

/** La contraseña, con cifras y símbolos distintos de las letras para no confundir 0 con O ni 1 con l. */
export function SecretText({ value }: { value: string }) {
  const chars = [...value];
  const step = Math.min(STEP, LONGEST / chars.length);
  return (
    <>
      <span className="visually-hidden">{value}</span>
      <span aria-hidden="true">
        {chars.map((char, index) => (
          <motion.span
            key={index}
            className={kind(char)}
            initial={{ opacity: 0, y: "45%" }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ ...enter, delay: index * step }}
          >
            {char}
          </motion.span>
        ))}
      </span>
    </>
  );
}
