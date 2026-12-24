import type { Language } from "./config";
import en from "./i18n/en.json";

export type Texts = typeof en;
export type ResolvedLanguage = "en";
const TEXTS: Record<ResolvedLanguage, Texts> = {
  en,
};

/** Autonyms keep the language picker usable after an accidental selection. */
export const LANGUAGE_OPTIONS: readonly {
  value: ResolvedLanguage;
  label: string;
}[] = [
  { value: "en", label: "English" },
];

export function resolveLanguage(
  _language: Language,
  _systemLanguage: string,
): ResolvedLanguage {
  // English only, whatever Settings or Windows ask for.
  return "en";
}

export function textsFor(language: ResolvedLanguage): Texts {
  return TEXTS[language];
}
