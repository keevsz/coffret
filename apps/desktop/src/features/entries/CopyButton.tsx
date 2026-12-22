import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { SwapIcon } from "../../components/SwapIcon";
import { useTexts } from "../../lib/i18n";

type Props = { label: string; primary?: boolean; onCopy: () => Promise<boolean> };

/** Confirma en el propio botón, justo donde se está mirando. */
export function CopyButton({ label, primary, onCopy }: Props) {
  const t = useTexts().entry;
  const [copied, setCopied] = useState(0);

  useEffect(() => {
    if (!copied) return;
    const timer = window.setTimeout(() => setCopied(0), 1600);
    return () => window.clearTimeout(timer);
  }, [copied]);

  return (
    <Button
      variant={primary ? "primary" : "secondary"}
      aria-label={label}
      onClick={async () => {
        if (await onCopy()) setCopied((count) => count + 1);
      }}
    >
      <SwapIcon name={copied ? "check" : "copy"} />
      {copied ? t.copied : t.copy}
    </Button>
  );
}
