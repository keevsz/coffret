import "./Switch.css";

type Props = { labelledBy: string; checked: boolean; onChange: (checked: boolean) => void };

/** Una casilla de verdad con aspecto de interruptor. El título lo pone quien la usa. */
export function Switch({ labelledBy, checked, onChange }: Props) {
  return (
    <span className="switch">
      <input
        type="checkbox"
        role="switch"
        aria-labelledby={labelledBy}
        checked={checked}
        onChange={(event) => onChange(event.target.checked)}
      />
      <span aria-hidden="true" />
    </span>
  );
}
