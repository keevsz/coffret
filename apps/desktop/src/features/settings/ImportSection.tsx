import { AnimatePresence } from "motion/react";
import { useState } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import * as api from "../../lib/api";
import { useTask } from "../../lib/hooks";
import { useTexts } from "../../lib/i18n";
import { ImportDialog } from "../import/ImportDialog";

type Props = { onImported: (result: api.SaveResult) => void };

export function ImportSection({ onImported }: Props) {
  const t = useTexts().import;
  const { busy, error, run } = useTask();
  const [file, setFile] = useState<{ source: string; preview: api.ImportPreview } | null>(null);

  const choose = () =>
    run(async () => {
      const source = await api.chooseImportFile(t.dialogTitle);
      if (source) setFile({ source, preview: await api.previewImport(source) });
    });

  return (
    <section aria-labelledby="import-title">
      <div className="settings-head">
        <div>
          <h2 id="import-title">{t.title}</h2>
          <p className="muted">{t.hint}</p>
        </div>
        <Button disabled={busy} onClick={choose}>
          {t.choose}
        </Button>
      </div>
      <ErrorMessage error={error} />
      <AnimatePresence propagate>
        {file && <ImportDialog {...file} onImported={onImported} onClose={() => setFile(null)} />}
      </AnimatePresence>
    </section>
  );
}
