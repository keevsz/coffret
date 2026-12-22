import { useEffect, useId, useRef } from "react";
import { Icon } from "./Icon";
import "./ColorChoice.css";

type Option = { color: string | null; label: string };
type Props = {
  legend: string;
  options: readonly Option[];
  value: string | null;
  customLabel: string;
  /** Mientras se arrastra por el selector de color; todavía no hay que guardar nada. */
  onPreview: (color: string) => void;
  onChange: (color: string | null) => void;
};

/** Colores preparados y uno libre. */
export function ColorChoice({ legend, options, value, customLabel, onPreview, onChange }: Props) {
  const name = useId();
  const custom = useRef<HTMLInputElement>(null);
  const isCustom = !options.some((option) => option.color === value);

  // El `onChange` de React salta con cada movimiento; el `change` del navegador, al terminar.
  useEffect(() => {
    const input = custom.current;
    if (!input) return;
    const commit = () => onChange(input.value);
    input.addEventListener("change", commit);
    return () => input.removeEventListener("change", commit);
  }, [onChange]);

  // A mano y no con `value`: React desharía cada movimiento hasta que se guardase.
  useEffect(() => {
    if (custom.current) custom.current.value = value ?? "#8a8a92";
  }, [value]);

  return (
    <fieldset className="colors">
      <legend className="visually-hidden">{legend}</legend>
      {options.map(({ color, label }) => (
        <label key={label} className="color" title={label}>
          <input type="radio" name={name} aria-label={label} checked={color === value} onChange={() => onChange(color)} />
          <span className="color-dot" ref={(dot) => dot?.style.setProperty("--dot", color ?? "var(--text)")} />
        </label>
      ))}
      <label className="color color-custom" title={customLabel} data-active={isCustom || undefined}>
        <input
          ref={custom}
          type="color"
          aria-label={customLabel}
          onInput={(event) => onPreview(event.currentTarget.value)}
        />
        <span className="color-dot" ref={(dot) => dot?.style.setProperty("--dot", isCustom && value ? value : "transparent")}>
          {!isCustom && <Icon name="plus" size={14} />}
        </span>
      </label>
    </fieldset>
  );
}
