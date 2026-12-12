/** Color conversions for the Colors category (#45). Pure functions. */
export interface Rgb { r: number; g: number; b: number; a: number }

function clamp(value: number, max: number) { return Math.min(max, Math.max(0, value)); }

export function parseColor(input: string): Rgb | null {
  const text = input.trim().toLowerCase();
  const hex = /^#([0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/.exec(text);
  if (hex) {
    let digits = hex[1]!;
    if (digits.length <= 4) digits = [...digits].map((d) => d + d).join('');
    const value = (i: number) => parseInt(digits.slice(i, i + 2), 16);
    return { r: value(0), g: value(2), b: value(4), a: digits.length === 8 ? Math.round((value(6) / 255) * 100) / 100 : 1 };
  }
  const fn = /^(rgba?|hsla?)\(\s*([^)]+)\)$/.exec(text);
  if (!fn) return null;
  const parts = fn[2]!.split(/[\s,/]+/).filter(Boolean);
  if (parts.length < 3) return null;
  const alpha = parts[3] === undefined ? 1 : parts[3].endsWith('%') ? parseFloat(parts[3]) / 100 : parseFloat(parts[3]);
  if (fn[1]!.startsWith('rgb')) {
    const channel = (p: string) => (p.endsWith('%') ? (parseFloat(p) / 100) * 255 : parseFloat(p));
    const [r, g, b] = parts.slice(0, 3).map(channel);
    if ([r, g, b, alpha].some((v) => Number.isNaN(v))) return null;
    return { r: Math.round(clamp(r!, 255)), g: Math.round(clamp(g!, 255)), b: Math.round(clamp(b!, 255)), a: clamp(alpha, 1) };
  }
  const h = ((parseFloat(parts[0]!) % 360) + 360) % 360;
  const s = clamp(parseFloat(parts[1]!) / 100, 1);
  const l = clamp(parseFloat(parts[2]!) / 100, 1);
  if ([h, s, l, alpha].some((v) => Number.isNaN(v))) return null;
  const k = (n: number) => (n + h / 30) % 12;
  const f = (n: number) => l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1));
  return { r: Math.round(f(0) * 255), g: Math.round(f(8) * 255), b: Math.round(f(4) * 255), a: clamp(alpha, 1) };
}

export function formats(color: Rgb): { label: string; value: string }[] {
  const hex = `#${[color.r, color.g, color.b].map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase()}${color.a < 1 ? Math.round(color.a * 255).toString(16).padStart(2, '0').toUpperCase() : ''}`;
  const r = color.r / 255, g = color.g / 255, b = color.b / 255;
  const max = Math.max(r, g, b), min = Math.min(r, g, b), l = (max + min) / 2;
  const d = max - min;
  const s = d === 0 ? 0 : d / (1 - Math.abs(2 * l - 1));
  let h = 0;
  if (d !== 0) h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  h = Math.round(((h * 60) + 360) % 360);
  const alpha = color.a < 1 ? ` / ${color.a}` : '';
  return [
    { label: 'HEX', value: hex },
    { label: 'RGB', value: `rgb(${color.r} ${color.g} ${color.b}${alpha})` },
    { label: 'HSL', value: `hsl(${h} ${Math.round(s * 100)}% ${Math.round(l * 100)}%${alpha})` },
  ];
}
