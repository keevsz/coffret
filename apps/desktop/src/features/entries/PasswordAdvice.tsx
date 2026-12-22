import { Notice } from "../../components/Notice";
import type { PasswordIssue } from "../../lib/api";
import { useTexts } from "../../lib/i18n";

/** Por qué conviene cambiar esta contraseña, y en qué orden hacerlo. */
export function PasswordAdvice({ issue }: { issue: PasswordIssue }) {
  const t = useTexts().review;
  return (
    <Notice tone="warning">
      {issue.weakness && <p>{t[issue.weakness]}</p>}
      {issue.repeated > 0 && <p>{t.repeated(issue.repeatedIn, issue.repeated - issue.repeatedIn.length)}</p>}
      <p className="muted">{t.howTo}</p>
    </Notice>
  );
}
