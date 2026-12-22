import { useEffect, useState } from "react";
import * as api from "../../lib/api";

/** Las contraseñas que conviene cambiar, por el número de su entrada. */
export function usePasswordIssues(revision: number) {
  const [issues, setIssues] = useState<ReadonlyMap<number, api.PasswordIssue>>(new Map());

  useEffect(() => {
    let active = true;
    api.passwordIssues().then(
      (found) => active && setIssues(new Map(found.map((issue) => [issue.id, issue]))),
      // Es solo un consejo: si falla, la lista ya enseña el error que haya.
      () => active && setIssues(new Map()),
    );
    return () => {
      active = false;
    };
  }, [revision]);

  return issues;
}
