import { Slider } from "@base-ui/react/slider";
import { useState } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import * as api from "../../lib/api";
import { useTask } from "../../lib/hooks";
import { useTexts } from "../../lib/i18n";
import "./PasswordGenerator.css";

const MIN = 12;
const MAX = 64;

type Props = { disabled: boolean; onGenerated: (password: string) => void };

export function PasswordGenerator({ disabled, onGenerated }: Props) {
  const t = useTexts().form;
  const [length, setLength] = useState(20);
  const { busy, error, run } = useTask();

  const generate = () => run(async () => onGenerated(await api.generatePassword(length)));

  return (
    <div className="generator">
      <Slider.Root
        className="slider"
        min={MIN}
        max={MAX}
        value={length}
        onValueChange={setLength}
        disabled={disabled}
      >
        <Slider.Label>{t.length}</Slider.Label>
        <Slider.Control className="slider-control">
          <Slider.Track className="slider-track">
            <Slider.Indicator className="slider-fill" />
            <Slider.Thumb className="slider-thumb" />
          </Slider.Track>
        </Slider.Control>
        <Slider.Value />
      </Slider.Root>
      <Button aria-label={t.generatePassword} disabled={disabled || busy} onClick={generate}>
        {t.generate}
      </Button>
      <ErrorMessage error={error} />
    </div>
  );
}
