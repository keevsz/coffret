import { useId, useState } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import * as api from "../../lib/api";
import { useTask } from "../../lib/hooks";
import "./PasswordGenerator.css";

const MIN = 12;
const MAX = 128;

type Props = { disabled: boolean; onGenerated: (password: string) => void };

export function PasswordGenerator({ disabled, onGenerated }: Props) {
  const id = useId();
  const [length, setLength] = useState("20");
  const { busy, error, setError, run } = useTask();

  function generate() {
    const value = Number(length);
    if (!Number.isInteger(value) || value < MIN || value > MAX) {
      return setError(`Elige una longitud entre ${MIN} y ${MAX}.`);
    }
    void run(async () => onGenerated(await api.generatePassword(value)));
  }

  return (
    <div className="generator">
      <label htmlFor={id}>Longitud</label>
      <input
        id={id}
        type="number"
        min={MIN}
        max={MAX}
        value={length}
        onChange={(event) => setLength(event.target.value)}
        onKeyDown={(event) => {
          if (event.key !== "Enter") return;
          event.preventDefault();
          generate();
        }}
      />
      <Button disabled={disabled || busy} onClick={generate}>
        Generar contraseña
      </Button>
      <ErrorMessage error={error} />
    </div>
  );
}
