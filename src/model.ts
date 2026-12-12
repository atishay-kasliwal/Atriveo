export const CATEGORY_IDS = ['text', 'code', 'links', 'images', 'colors', 'files', 'snippets'] as const;
export type CategoryId = (typeof CATEGORY_IDS)[number];
export type Appearance = 'system' | 'light' | 'dark';

export const CATEGORIES: Record<CategoryId, { label: string; hint: string }> = {
  text: { label: 'Text', hint: 'Notes, words, and the little things worth keeping.' },
  code: { label: 'Code', hint: 'A home for useful lines of code.' },
  links: { label: 'Links', hint: 'Good finds, all in one place.' },
  images: { label: 'Images', hint: 'A little visual inspiration.' },
  colors: { label: 'Colors', hint: 'Keep your favorite shades close.' },
  files: { label: 'Files', hint: 'Useful references, within reach.' },
  snippets: { label: 'Snippets', hint: 'The things you come back to.' },
};

export interface WorkspaceItem {
  id: string;
  category: CategoryId;
  title: string;
  content: string;
  meta: string;
  pinned?: boolean;
  artwork?: 'dunes' | 'paper';
  permanent?: boolean;
  revision?: number;
  swatch?: string;
}

// Deliberately synthetic, bundled fixtures. Nothing is read from the clipboard or disk.
export const SAMPLE_ITEMS: readonly WorkspaceItem[] = [
  { id: 'text-review', category: 'text', title: 'Notes for the next review', content: 'Compare a few directions.\nKeep the useful things close.', meta: 'Pinned · Sample note', pinned: true },
  { id: 'text-later', category: 'text', title: 'A line for later', content: 'Send the draft after review.', meta: 'Sample note' },
  { id: 'text-reading', category: 'text', title: 'Reading list', content: 'Three links worth revisiting.', meta: 'Sample note' },
  { id: 'code-history', category: 'code', title: 'history.ts', content: 'const items = history.filter(\n  item => !item.excluded\n);', meta: 'TypeScript · Sample code' },
  { id: 'code-settings', category: 'code', title: 'settings.json', content: '{\n  "appearance": "system",\n  "workspace": "local"\n}', meta: 'JSON · Sample code' },
  { id: 'link-workspace', category: 'links', title: 'Workspace review', content: 'https://example.org/review', meta: 'Sample link · No requests made' },
  { id: 'link-design', category: 'links', title: 'Design notes', content: 'https://example.org/design', meta: 'Sample link · No requests made' },
  { id: 'link-reading', category: 'links', title: 'Reading list', content: 'https://example.org/reading', meta: 'Sample link' },
  { id: 'image-dunes', category: 'images', title: 'Warm afternoon', content: 'An original illustration of soft dunes in sand and clay tones.', meta: 'Bundled sample illustration', artwork: 'dunes' },
  { id: 'image-paper', category: 'images', title: 'Light study', content: 'An original illustration of layered paper on a slate-blue background.', meta: 'Bundled sample illustration', artwork: 'paper' },
  { id: 'color-pearl', category: 'colors', title: 'Pearl', content: '#F3EFE9', meta: 'Sample color · RGB 243, 239, 233', swatch: '#F3EFE9' },
  { id: 'color-clay', category: 'colors', title: 'Warm clay', content: '#B29A8B', meta: 'Sample color · RGB 178, 154, 139', swatch: '#B29A8B' },
  { id: 'color-slate', category: 'colors', title: 'Deep slate', content: '#4A5061', meta: 'Sample color · RGB 74, 80, 97', swatch: '#4A5061' },
  { id: 'file-guide', category: 'files', title: 'Project guide.pdf', content: 'A synthetic file card. No file is linked, opened, or preserved.', meta: 'Sample reference · No linked file' },
  { id: 'file-notes', category: 'files', title: 'Design notes.md', content: 'A synthetic file card for a future local reference.', meta: 'Sample reference · No linked file' },
  { id: 'snippet-reply', category: 'snippets', title: 'A thoughtful reply', content: 'Thanks for sharing this. I’ll take a closer look and get back to you.', meta: 'Sample snippet' },
  { id: 'snippet-reminder', category: 'snippets', title: 'Before you begin', content: 'Make it useful. Keep it simple. Leave room to grow.', meta: 'Sample snippet', pinned: true },
];

export function searchItems(items: readonly WorkspaceItem[], query: string): readonly WorkspaceItem[] {
  const words = query.trim().toLocaleLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) return [];
  return items.filter((item) => {
    const haystack = `${item.title} ${item.content} ${CATEGORIES[item.category].label}`.toLocaleLowerCase();
    return words.every((word) => haystack.includes(word));
  });
}
