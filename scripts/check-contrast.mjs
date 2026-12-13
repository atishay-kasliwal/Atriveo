// WCAG 2.2 contrast check for the theme tokens (#77). Text tokens need 4.5:1
// (most labels are small); the focus ring needs 3:1 (non-text contrast).
// Each is checked against every solid background it can appear on.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

const css = await readFile(new URL('../src/tokens.css', import.meta.url), 'utf8');
const block = (selector) => {
  const start = css.indexOf(`${selector} {`);
  assert.ok(start >= 0, `missing ${selector}`);
  const body = css.slice(start, css.indexOf('}', start));
  const expand = (hex) => (hex.length === 4 ? `#${[...hex.slice(1)].map((c) => c + c).join('')}` : hex);
  return Object.fromEntries([...body.matchAll(/--([\w-]+):\s*(#(?:[0-9a-f]{3}){1,2})\s*;/gi)].map((m) => [m[1], expand(m[2])]));
};
const luminance = (hex) => {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const ratio = (a, b) => {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
};

const themes = { light: block(':root'), dark: { ...block(':root'), ...block("html[data-theme='dark']") } };
// Solid backgrounds behind text: window, dialog, hovered card, selected card.
const backgrounds = ['surface-solid', 'dialog', 'card-hover', 'selected'];
const minimums = { text: 4.5, muted: 4.5, faint: 4.5, warning: 4.5, focus: 3 };
const failures = [];
for (const [theme, tokens] of Object.entries(themes)) {
  for (const [token, minimum] of Object.entries(minimums)) {
    for (const background of backgrounds) {
      const value = ratio(tokens[token], tokens[background]);
      if (value < minimum) failures.push(`${theme} --${token} on --${background}: ${value.toFixed(2)} < ${minimum}`);
    }
  }
}
assert.deepEqual(failures, [], 'Theme colors must meet WCAG AA contrast.');
console.log('Contrast: text, muted, faint and warning ≥ 4.5:1 and focus ≥ 3:1 on every solid background, light and dark.');
