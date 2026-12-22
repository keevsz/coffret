import { useId, useState, type InputHTMLAttributes, type ReactNode } from "react";
import { Button } from "./Button";
import { SwapIcon } from "./SwapIcon";
import { privateInput } from "./TextField";
import { useTexts } from "../lib/i18n";

type Props = Omit<InputHTMLAttributes<HTMLInputElement>, "onChange" | "value" | "type"> & {
  label: string;
  value: string;
  onChange: (value: string) => void;
  hint?: ReactNode;
};

export function PasswordField({ label, value, onChange, hint, autoComplete = "off", ...rest }: Props) {
  const t = useTexts();
  const id = useId();
  const [visible, setVisible] = useState(false);
  return (
    <div className="field">
      <label htmlFor={id}>{label}</label>
      <div className="password-row">
        <input
          id={id}
          type={visible ? "text" : "password"}
          value={value}
          onChange={(event) => onChange(event.target.value)}
          aria-describedby={hint ? `${id}-hint` : undefined}
          {...privateInput}
          autoComplete={autoComplete}
          {...rest}
        />
        <Button
          variant="ghost"
          aria-label={visible ? t.common.hide(label) : t.common.show(label)}
          aria-pressed={visible}
          disabled={rest.disabled}
          onClick={() => setVisible(!visible)}
        >
          <SwapIcon name={visible ? "eyeOff" : "eye"} />
        </Button>
      </div>
      {hint && <p id={`${id}-hint`} className="field-hint">{hint}</p>}
    </div>
  );
}
