import { createContext, useContext, useEffect, useState, type ReactNode } from "react";
import { FALLBACK, LANGUAGES, type Texts } from "./languages";

type Value = { t: Texts; setLanguage: (code: string) => void };
const LanguageContext = createContext<Value>({ t: FALLBACK.texts, setLanguage: () => {} });

export function LanguageProvider({ children }: { children: ReactNode }) {
  const [code, setLanguage] = useState("es");
  const { texts } = LANGUAGES[code] ?? FALLBACK;

  // Para que los lectores de pantalla pronuncien bien.
  useEffect(() => {
    document.documentElement.lang = code;
  }, [code]);

  return <LanguageContext.Provider value={{ t: texts, setLanguage }}>{children}</LanguageContext.Provider>;
}

export const useLanguage = () => useContext(LanguageContext);
export const useTexts = () => useLanguage().t;
