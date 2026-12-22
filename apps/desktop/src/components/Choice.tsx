import { motion } from "motion/react";
import { useId } from "react";
import { slide } from "../lib/motion";
import "./Choice.css";

type Props<T extends number> = {
  legend: string;
  options: readonly T[];
  value: T;
  label: (option: T) => string;
  disabled?: boolean;
  onChange: (option: T) => void;
};

/** Pocas opciones excluyentes. Son botones de radio de verdad: funcionan con las flechas. */
export function Choice<T extends number>({ legend, options, value, label, disabled, onChange }: Props<T>) {
  const id = useId();
  return (
    <fieldset className="choice" disabled={disabled}>
      <legend>{legend}</legend>
      <div>
        {options.map((option) => (
          <label key={option}>
            <input type="radio" name={id} checked={option === value} onChange={() => onChange(option)} />
            {option === value && <motion.span className="choice-thumb" layoutId={id} transition={slide} />}
            <span>{label(option)}</span>
          </label>
        ))}
      </div>
    </fieldset>
  );
}
