/** Local, offline details for code (#42) and links (#43). Pure functions. */

const LANGUAGES: readonly [string, RegExp[]][] = [
  ['JSON', [/^\s*[[{][\s\S]*[\]}]\s*$/]],
  ['Rust', [/\bfn\s+\w+\s*\(/, /\blet\s+mut\b/, /\bimpl\b/, /::\w+/, /\bpub\s+(fn|struct|enum)\b/]],
  ['TypeScript', [/:\s*(string|number|boolean)\b/, /\binterface\s+\w+/, /\bexport\s+(type|interface)\b/, /\bas\s+const\b/]],
  ['JavaScript', [/\b(const|let)\s+\w+\s*=/, /=>/, /\bfunction\s+\w*\s*\(/, /console\.log\(/]],
  ['Python', [/^\s*def\s+\w+\(.*\):/m, /^\s*import\s+\w+/m, /\bself\b/, /^\s*from\s+\w+\s+import\b/m]],
  ['SQL', [/\bSELECT\b[\s\S]*\bFROM\b/i, /\b(INSERT\s+INTO|UPDATE\s+\w+\s+SET|CREATE\s+TABLE)\b/i]],
  ['HTML', [/<\/?(div|span|html|body|p|a|section)\b[^>]*>/i]],
  ['CSS', [/[.#]?[\w-]+\s*\{[^}]*:[^}]*;[^}]*\}/]],
  ['Shell', [/^\s*(sudo|cd|ls|echo|export|npm|git|cargo|brew)\s/m, /\$\(\w+/]],
  ['Go', [/\bfunc\s+\w+\(/, /\bpackage\s+main\b/, /:=/]],
  ['Swift', [/\bfunc\s+\w+\(.*\)\s*(->|\{)/, /\bvar\s+\w+\s*:/, /\bguard\s+let\b/]],
  ['Java', [/\bpublic\s+(static\s+)?(class|void)\b/, /System\.out\.println/]],
  ['C/C++', [/#include\s*[<"]/, /\bint\s+main\s*\(/, /std::/]],
];

/** Best guess at a programming language, or null when unsure. */
export function detectLanguage(code: string): string | null {
  const text = code.slice(0, 20_000);
  if (/^\s*[[{]/.test(text)) {
    try { JSON.parse(text); return 'JSON'; } catch { /* not JSON */ }
  }
  let best: [string, number] | null = null;
  for (const [name, patterns] of LANGUAGES) {
    if (name === 'JSON') continue;
    const score = patterns.filter((pattern) => pattern.test(text)).length;
    if (score >= 2 && (!best || score > best[1])) best = [name, score];
  }
  return best?.[0] ?? null;
}

export function lineCount(text: string): number {
  return text.length === 0 ? 0 : text.split(/\r\n|\r|\n/).length;
}

export interface LinkDetails { host: string; path: string; secure: boolean }

/** Parse a single http(s) link without contacting it. */
export function linkDetails(text: string): LinkDetails | null {
  const trimmed = text.trim();
  if (!/^https?:\/\/\S+$/i.test(trimmed)) return null;
  try {
    const url = new URL(trimmed);
    return { host: url.hostname, path: `${url.pathname}${url.search}`.replace(/^\/$/, ''), secure: url.protocol === 'https:' };
  } catch {
    return null;
  }
}
