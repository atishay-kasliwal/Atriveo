import { useEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent, type PointerEvent as ReactPointerEvent, type ReactNode } from 'react';
import { Code, Command, FileText, Files, Image, Link, LockKeyhole, Minus, Monitor, Moon, Palette, Pin, Plus, Search, Settings2, ShieldCheck, StickyNote, Sun, Type, X, type LucideIcon } from 'lucide-react';
import { CATEGORIES, CATEGORY_IDS, SAMPLE_ITEMS, searchItems, type Appearance, type CategoryId, type WorkspaceItem } from './model';
import { formats as colorFormats, parseColor } from './colors';
import { detectLanguage, lineCount, linkDetails } from './content';
import { BackupSection } from './Backup';
import { usePaste } from './Paste';
import { createCollection, deleteCollection, listCollections, setInCollection, type Collection, deleteItems, pinItems, undoDelete, editItemText, itemFiles, type FileReference, updateItem, itemThumbnail, type ThumbnailReason, readRetention, saveRetention, setPinned, type Retention, copyItem, copyPrivate, deleteAllHistory, deleteItem, listExclusions, listPrivate, readPrivateText, listHistory, setExclusion, type Exclusions, readCaptureStatus, readFoundationStatus, readHistoryStatus, readItemText, readSettings, saveSettings, setAsideHistory, setCapture, type CaptureStatus, type FoundationStatus, type HistoryItem, type HistoryStatus, type SettingsStorage, type WorkspaceSettings, type LayoutPreset, summonShortcut, launchAtLogin, shortcutFromEvent, shortcutLabel, type ShortcutState, type ShortcutProblem } from './foundation';

const CAPTURE_LABELS: Record<CaptureStatus['state'], string> = {
  off: 'Capture off',
  on: 'Capturing',
  paused: 'Paused',
  permissionNeeded: 'Permission needed',
  historyUnavailable: 'History unavailable',
  storageFull: 'Storage full',
};

const KEEP_DAYS: readonly [number, string][] = [[7, '1 week'], [30, '1 month'], [90, '3 months'], [365, '1 year'], [0, 'Forever']];
const KEEP_ITEMS: readonly [number, string][] = [[1000, '1,000 items'], [5000, '5,000 items'], [20000, '20,000 items'], [0, 'No item limit']];
const KEEP_BYTES: readonly [number, string][] = [[512 * 1024 * 1024, '512 MB'], [2 * 1024 * 1024 * 1024, '2 GB'], [10 * 1024 * 1024 * 1024, '10 GB'], [0, 'No size limit']];

function ago(ms: number): string {
  const seconds = Math.max(0, Math.round((Date.now() - ms) / 1000));
  if (seconds < 60) return 'Just now';
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return `${minutes} min ago`;
  const hours = Math.round(minutes / 60);
  if (hours < 24) return `${hours} h ago`;
  return new Date(ms).toLocaleDateString();
}

function toWorkspaceItem(item: HistoryItem): WorkspaceItem {
  const firstLine = item.preview?.split(/\r?\n/).find((line) => line.trim())?.trim();
  const fallback = item.formats.includes('text/uri-list') ? 'File reference' : item.formats.some((f) => f.startsWith('image/')) ? 'Image' : 'Clipboard item';
  const title = firstLine ? (firstLine.length > 60 ? `${firstLine.slice(0, 59)}…` : firstLine) : fallback;
  const swatch = item.category === 'colors' && item.preview && /^#[0-9a-f]{3,8}$/i.test(item.preview.trim()) ? item.preview.trim() : undefined;
  const language = item.category === 'code' && item.preview ? detectLanguage(item.preview) : null;
  const host = item.category === 'links' && item.preview ? linkDetails(item.preview)?.host : undefined;
  return { revision: item.revision, permanent: item.permanent, id: item.id, category: item.category, title, content: item.preview ?? '', meta: `${ago(item.updatedAt)}${item.formats.some((f) => f.startsWith('image/')) ? ' · Image' : ''}${language ? ` · ${language}` : ''}${host ? ` · ${host}` : ''}`, pinned: item.pinned, swatch };
}

function historyText(history: HistoryStatus): string {
  switch (history.health) {
    case 'ready':
    case 'created': {
      const count = history.itemCount ?? 0;
      return `Encrypted on this device · ${count} ${count === 1 ? 'item' : 'items'}.`;
    }
    case 'keysMissing': return 'Saved history can’t be unlocked because its key is missing. It has not been changed.';
    case 'damaged': return 'Saved history can’t be read. It has not been changed.';
    case 'newerVersion': return 'Saved history is from a newer version of Atriveo and was left untouched.';
    case 'keystoreUnavailable': return 'The system keychain is unavailable, so history stays locked. Nothing was changed.';
    case 'unavailable': return 'History storage is unavailable on this device right now.';
  }
}

const STORAGE_NOTES: Record<SettingsStorage, string> = {
  browser: 'Layout and appearance reset when this preview reloads.',
  saved: 'Layout and appearance are saved on this device.',
  firstRun: 'Layout and appearance are saved on this device.',
  recovered: 'Saved preferences could not be read, so defaults were restored. The unreadable file was kept aside, not deleted.',
  unavailable: 'Preferences cannot be saved on this device right now. Changes last until Atriveo quits.',
};

const ICONS: Record<CategoryId, LucideIcon> = { text: Type, code: Code, links: Link, images: Image, colors: Palette, files: Files, snippets: StickyNote };

function Artwork({ kind }: { kind: 'dunes' | 'paper' }) {
  return kind === 'dunes' ? (
    <svg viewBox="0 0 400 164" role="img" aria-label="Soft sand and clay dunes" preserveAspectRatio="xMidYMid slice">
      <rect width="400" height="164" fill="#e1ceb5" />
      <path d="M0 112Q176 0 400 74V164H0Z" fill="#b99b85" />
      <path d="M0 150Q224 30 400 100V164H0Z" fill="#9d8377" />
    </svg>
  ) : (
    <svg viewBox="0 0 400 164" role="img" aria-label="Layered ivory and clay paper on slate blue" preserveAspectRatio="xMidYMid slice">
      <rect width="400" height="164" fill="#bac3d3" />
      <rect x="82" y="27" width="155" height="137" rx="10" fill="#f0e5d1" />
      <rect x="108" y="44" width="155" height="137" rx="10" fill="#d5c1ad" />
      <rect x="134" y="62" width="155" height="137" rx="10" fill="#ab9185" />
    </svg>
  );
}

function Dialog({ title, children, onClose, className = '' }: { title: string; children: ReactNode; onClose: () => void; className?: string }) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const dialog = ref.current;
    dialog?.showModal();
    return () => { dialog?.close(); };
  }, []);
  return (
    <dialog ref={ref} className={`dialog ${className}`} aria-label={title} onClose={(event) => { if (!event.currentTarget.open) onClose(); }} onClick={(event) => { if (event.target === event.currentTarget) ref.current?.close(); }}>
      <div className="dialog-heading"><h2 dir="auto">{title}</h2><button type="button" className="icon-button" aria-label="Close dialog" onClick={() => ref.current?.close()}><X size={17} /></button></div>
      {children}
    </dialog>
  );
}

function ItemCard({ item, onOpen, compact = false, selected }: { item: WorkspaceItem; onOpen: (item: WorkspaceItem) => void; compact?: boolean; selected?: boolean }) {
  const Icon = ICONS[item.category];
  return (
    <button type="button" data-item-id={item.id} aria-pressed={selected === undefined ? undefined : selected} className={`content-card ${item.pinned ? 'is-pinned' : ''} ${compact ? 'search-card' : ''} ${selected ? 'is-selected' : ''}`} onClick={() => onOpen(item)} aria-label={`Preview ${item.title}`}>
      {compact && <span className="result-category"><Icon size={13} />{CATEGORIES[item.category].label}</span>}
      {item.artwork && <div className="card-artwork"><Artwork kind={item.artwork} /></div>}
      {item.swatch && <div className="color-swatch" style={{ backgroundColor: item.swatch }} />}
      {item.category === 'files' && <span className="file-mark"><FileText size={23} strokeWidth={1.4} /></span>}
      <span className="card-title" dir="auto">{item.title}{item.pinned && <Pin size={12} className="pin-mark" aria-label="Pinned sample" />}</span>
      {!item.artwork && <span dir="auto" className={`card-content ${item.category === 'code' ? 'code-content' : ''} ${item.swatch ? 'color-value' : ''}`}>{item.category === 'links' ? item.content.replace('https://', '') : item.content}</span>}
      <span className="card-meta">{item.meta}</span>
    </button>
  );
}

const SHORTCUT_PROBLEMS: Record<ShortcutProblem, (mac: boolean) => string> = {
  invalid: () => 'That key can’t be used. Try a letter, number or function key.',
  needsModifier: (mac) => `Add ${mac ? '⌘, Control or Option' : 'Ctrl, Alt or Windows'} so the shortcut doesn’t get in the way of typing.`,
  reserved: () => 'Your system or most apps already use that shortcut. Try another.',
  inUse: () => 'Another app is already using that shortcut. Try another.',
};

function App() {
  const [items, setItems] = useState<readonly WorkspaceItem[]>([]);
  const [expanded, setExpanded] = useState<readonly CategoryId[]>(['text', 'code', 'links', 'images']);
  const [appearance, setAppearance] = useState<Appearance>('system');
  const [systemDark, setSystemDark] = useState(() => window.matchMedia('(prefers-color-scheme: dark)').matches);
  const [query, setQuery] = useState('');
  const [selected, setSelected] = useState<WorkspaceItem | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [notice, setNotice] = useState('');
  const [status, setStatus] = useState<FoundationStatus | null>(null);
  const [statusFailed, setStatusFailed] = useState(false);
  const [keepRunning, setKeepRunning] = useState(true);
  const [summon, setSummon] = useState<string | null>(null);
  const [shortcut, setShortcut] = useState<ShortcutState | null>(null);
  const [recording, setRecording] = useState(false);
  const [login, setLogin] = useState<{ enabled: boolean; available: boolean } | null>(null);
  const [storage, setStorage] = useState<SettingsStorage>('browser');
  const [settingsLoaded, setSettingsLoaded] = useState(false);
  const lastSaved = useRef('');
  const [history, setHistory] = useState<HistoryStatus | null>(null);
  const [historyConfirm, setHistoryConfirm] = useState(false);
  const [historyBusy, setHistoryBusy] = useState(false);
  const search = useRef<HTMLInputElement>(null);
  const dark = appearance === 'dark' || (appearance === 'system' && systemDark);
  const [captureEnabled, setCaptureEnabled] = useState(false);
  const [capture, setCaptureStatus] = useState<CaptureStatus | null>(null);
  const [remoteResults, setRemoteResults] = useState<readonly WorkspaceItem[]>([]);
  const [detail, setDetail] = useState<{ text: string | null; truncated: boolean } | null>(null);
  const [exclusions, setExclusions] = useState<Exclusions | null>(null);
  const [newExclusion, setNewExclusion] = useState('');
  const [retention, setRetention] = useState<Retention | null>(null);
  const [draft, setDraft] = useState<string | null>(null);
  const [selecting, setSelecting] = useState(false);
  const [collectionList, setCollectionList] = useState<Collection[]>([]);
  const [activeCollection, setActiveCollection] = useState<string | null>(null);
  const [itemCollections, setItemCollections] = useState<string[]>([]);
  const [newCollection, setNewCollection] = useState('');
  const [searchCategory, setSearchCategory] = useState<CategoryId | null>(null);
  const [presets, setPresets] = useState<LayoutPreset[]>([]);
  const [presetName, setPresetName] = useState('');
  const [widths, setWidths] = useState<Partial<Record<CategoryId, number>>>({});
  const [picked, setPicked] = useState<ReadonlySet<string>>(new Set());
  const [undoable, setUndoable] = useState<string[] | null>(null);
  const [menu, setMenu] = useState<{ item: WorkspaceItem; x: number; y: number } | null>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const [fileRefs, setFileRefs] = useState<FileReference[] | null>(null);
  const [preview, setPreview] = useState<{ dataUrl: string | null; reason: ThumbnailReason | null } | null>(null);
  const desktopHistory = capture !== null && history !== null && (history.health === 'ready' || history.health === 'created');
  const results = desktopHistory ? remoteResults : searchItems(items, query).filter((item) => !searchCategory || item.category === searchCategory);
  const searching = query.trim().length > 0;
  const hidden = CATEGORY_IDS.filter((id) => !expanded.includes(id));
  const modifier = navigator.platform.toLowerCase().includes('mac') ? '⌘' : 'Ctrl';

  useEffect(() => {
    const media = window.matchMedia('(prefers-color-scheme: dark)');
    const onChange = () => setSystemDark(media.matches);
    media.addEventListener('change', onChange);
    return () => media.removeEventListener('change', onChange);
  }, []);
  useEffect(() => { document.documentElement.dataset.theme = dark ? 'dark' : 'light'; }, [dark]);
  useEffect(() => {
    let active = true;
    readFoundationStatus().then((value) => { if (active) setStatus(value); }).catch(() => { if (active) setStatusFailed(true); });
    return () => { active = false; };
  }, []);
  // Bumped when a restore or switch puts a different history in use.
  const [historyEpoch, setHistoryEpoch] = useState(0);
  useEffect(() => {
    let active = true;
    readHistoryStatus().then((value) => { if (active) setHistory(value); }).catch(() => { if (active) setHistory({ health: 'unavailable', encrypted: true, itemCount: null, otherHistory: false }); });
    return () => { active = false; };
  }, [historyEpoch]);
  useEffect(() => {
    let active = true;
    readSettings().then((result) => {
      if (!active || !result) return;
      const { settings } = result;
      setAppearance(settings.appearance);
      setExpanded(settings.expandedCategories);
      setKeepRunning(settings.keepRunningInBackground);
      setCaptureEnabled(settings.captureEnabled);
      setWidths(settings.columnWidths);
      setPresets(settings.layoutPresets);
      setSummon(settings.summonShortcut);
      setStorage(result.storage);
      lastSaved.current = JSON.stringify(settings);
      setSettingsLoaded(true);
      if (result.storage === 'recovered') setNotice('Saved preferences could not be read. Defaults were restored.');
      if (result.storage === 'unavailable') setNotice('Preferences cannot be saved on this device right now.');
    }).catch(() => { if (active) setStorage('unavailable'); });
    return () => { active = false; };
  }, [historyEpoch]);
  useEffect(() => {
    if (!settingsLoaded) return;
    const next: WorkspaceSettings = { appearance, expandedCategories: expanded, keepRunningInBackground: keepRunning, captureEnabled, columnWidths: widths, layoutPresets: presets, summonShortcut: summon };
    const key = JSON.stringify(next);
    if (key === lastSaved.current) return;
    lastSaved.current = key;
    saveSettings(next).then((result) => setStorage(result.storage)).catch(() => setStorage('unavailable'));
  }, [settingsLoaded, appearance, expanded, keepRunning, captureEnabled, widths, presets, summon]);
  // Capture status: poll once a second in the desktop app (content-free).
  useEffect(() => {
    let active = true;
    const tick = () => readCaptureStatus().then((value) => { if (active) setCaptureStatus(value); }).catch(() => { if (active) setCaptureStatus(null); });
    tick();
    const timer = window.setInterval(tick, 1000);
    return () => { active = false; window.clearInterval(timer); };
  }, []);
  // Reload the visible categories whenever history changes.
  const revision = capture?.historyRevision;
  useEffect(() => {
    if (!desktopHistory) return;
    let active = true;
    const load = capture?.private
      ? listPrivate().then((found) => found.map((item) => ({ ...toWorkspaceItem(item), meta: `${ago(item.updatedAt)} · Private, not saved` })))
      : Promise.all(expanded.map((category) => listHistory({ category, collection: activeCollection ?? undefined }))).then((lists) => lists.flat().map(toWorkspaceItem));
    load.then((found) => { if (active) setItems(found); }).catch(() => { if (active) setNotice('History could not be loaded.'); });
    return () => { active = false; };
  }, [desktopHistory, revision, expanded, capture?.private, activeCollection]);
  // Collections list (and which ones contain the open item).
  useEffect(() => {
    if (!desktopHistory) return;
    let active = true;
    listCollections(selected && !capture?.private ? selected.id : undefined).then((value) => {
      if (!active) return;
      setCollectionList(value.collections);
      setItemCollections(value.itemIn);
      if (activeCollection && !value.collections.some((c) => c.id === activeCollection)) setActiveCollection(null);
    }).catch(() => undefined);
    return () => { active = false; };
  }, [desktopHistory, revision, selected, capture?.private, activeCollection]);
  // Search the encrypted history (desktop) as the user types.
  useEffect(() => {
    if (!desktopHistory || !query.trim()) { setRemoteResults([]); return; }
    let active = true;
    const timer = window.setTimeout(() => {
      listHistory({ query, category: searchCategory ?? undefined }).then((found) => { if (active) setRemoteResults(found.map(toWorkspaceItem)); }).catch(() => { if (active) setRemoteResults([]); });
    }, 150);
    return () => { active = false; window.clearTimeout(timer); };
  }, [desktopHistory, query, revision, searchCategory]);
  // Exclusions are loaded when settings open (desktop history only).
  useEffect(() => {
    if (!settingsOpen || !desktopHistory) return;
    let active = true;
    listExclusions().then((value) => { if (active) setExclusions(value); }).catch(() => { if (active) setExclusions(null); });
    readRetention().then((value) => { if (active) setRetention(value); }).catch(() => { if (active) setRetention(null); });
    summonShortcut().then((value) => { if (active) setShortcut(value); }).catch(() => { if (active) setShortcut(null); });
    launchAtLogin().then((value) => { if (active) setLogin(value); }).catch(() => { if (active) setLogin(null); });
    return () => { active = false; setRecording(false); };
  }, [settingsOpen, desktopHistory, historyEpoch]);
  function changeShortcut(next: string | null) {
    setRecording(false);
    summonShortcut({ shortcut: next }).then((value) => { setShortcut(value); setSummon(value.shortcut); }).catch(() => setNotice('The shortcut could not be changed.'));
  }
  function recordShortcut(event: ReactKeyboardEvent) {
    if (!recording) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === 'Escape') { setRecording(false); return; }
    const next = shortcutFromEvent(event);
    if (next) changeShortcut(next);
  }
  function toggleLogin(enabled: boolean) {
    launchAtLogin(enabled).then(setLogin).catch(() => setLogin({ enabled: !enabled, available: false }));
  }
  useEffect(() => { setDraft(null); }, [selected?.id]);
  function saveDraft() {
    if (!selected || draft === null) return;
    editItemText(selected.id, selected.revision ?? 0, draft).then((next) => {
      if (next === null) { setNotice('This item changed since you opened it. Your edit wasn’t saved.'); setSelected(null); return; }
      setSelected({ ...selected, revision: next, content: draft });
      setDetail({ text: draft, truncated: false });
      setDraft(null);
      setNotice('Edit saved. The original text is kept.');
    }).catch(() => setNotice('This text can’t be edited.'));
  }
  // File references: names and local availability, checked on open only.
  useEffect(() => {
    setFileRefs(null);
    if (!selected || !desktopHistory || capture?.private || selected.category !== 'files') return;
    let active = true;
    itemFiles(selected.id).then((value) => { if (active) setFileRefs(value); }).catch(() => { if (active) setFileRefs([]); });
    return () => { active = false; };
  }, [selected, desktopHistory, capture?.private]);
  // Image preview (restricted helper) for image items in history.
  useEffect(() => {
    setPreview(null);
    if (!selected || !desktopHistory || capture?.private || selected.category !== 'images') return;
    let active = true;
    itemThumbnail(selected.id).then((value) => { if (active) setPreview(value); }).catch(() => { if (active) setPreview({ dataUrl: null, reason: 'failed' }); });
    return () => { active = false; };
  }, [selected, desktopHistory, capture?.private]);
  // Full text for the detail view of a real history item.
  useEffect(() => {
    setDetail(null);
    if (!selected || !desktopHistory) return;
    let active = true;
    (capture?.private ? readPrivateText(selected.id) : readItemText(selected.id)).then((value) => { if (active) setDetail(value); }).catch(() => { if (active) setDetail({ text: null, truncated: false }); });
    return () => { active = false; };
  }, [selected, desktopHistory, capture?.private]);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const typing = event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement || event.target instanceof HTMLSelectElement;
      if (event.key === '/' && !typing && !selected && !settingsOpen) {
        event.preventDefault();
        search.current?.focus();
        return;
      }
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k' && !selected && !settingsOpen) {
        event.preventDefault();
        search.current?.focus();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [selected, settingsOpen]);

  /** Arrow keys move between cards: up/down within a column, left/right
   *  across columns at the same position. ⌘C / Ctrl+C copies the card. */
  const direct = usePaste(desktopHistory, capture?.private === true, historyEpoch, setNotice);

  /** Paste the picked items one by one, in the order they were picked. */
  function startQueue() {
    const known = new Map([...items, ...results].map((item) => [item.id, item.title]));
    direct.start([...picked].map((id) => ({ id, title: known.get(id) ?? 'Item' })));
    setPicked(new Set());
    setSelecting(false);
  }

  function moveBetweenCards(event: ReactKeyboardEvent<HTMLDivElement>) {
    const card = (event.target as HTMLElement).closest<HTMLButtonElement>('.content-card');
    if (!card) return;
    const id = card.dataset.itemId;
    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'c' && id && desktopHistory && !window.getSelection()?.toString()) {
      event.preventDefault();
      (capture?.private ? copyPrivate(id) : copyItem(id)).then((ok) => setNotice(ok ? 'Copied.' : 'Couldn’t copy right now.')).catch(() => setNotice('Couldn’t copy right now.'));
      return;
    }
    if (!['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
    const columns = [...event.currentTarget.querySelectorAll<HTMLElement>('.category-column')].map((column) => [...column.querySelectorAll<HTMLButtonElement>('.content-card')]);
    const col = columns.findIndex((cards) => cards.includes(card));
    if (col < 0) return;
    const row = columns[col]!.indexOf(card);
    let target: HTMLButtonElement | undefined;
    if (event.key === 'ArrowDown') target = columns[col]![row + 1];
    if (event.key === 'ArrowUp') target = columns[col]![row - 1];
    if (event.key === 'Home') target = columns[col]![0];
    if (event.key === 'End') target = columns[col]!.at(-1);
    if (event.key === 'ArrowRight' || event.key === 'ArrowLeft') {
      const step = event.key === 'ArrowRight' ? 1 : -1;
      for (let c = col + step; c >= 0 && c < columns.length; c += step) {
        const cards = columns[c]!;
        if (cards.length) { target = cards[Math.min(row, cards.length - 1)]; break; }
      }
    }
    if (target) { event.preventDefault(); target.focus(); target.scrollIntoView({ block: 'nearest', inline: 'nearest' }); }
  }

  /** Open a card, or toggle it while selecting several. */
  function openOrPick(item: WorkspaceItem) {
    if (!selecting) { setSelected(item); return; }
    setPicked((current) => { const next = new Set(current); if (next.has(item.id)) next.delete(item.id); else next.add(item.id); return next; });
  }

  function afterDelete(ids: string[], count: number) {
    setUndoable(ids);
    setNotice(`${count} ${count === 1 ? 'item' : 'items'} deleted.`);
    window.setTimeout(() => setUndoable((current) => (current === ids ? null : current)), 15_000);
  }

  function bulkDelete() {
    const ids = [...picked];
    deleteItems(ids).then((count) => { setPicked(new Set()); setSelecting(false); afterDelete(ids, count); }).catch(() => setNotice('Those items couldn’t be deleted.'));
  }

  function bulkPin(pinned: boolean) {
    const ids = [...picked];
    pinItems(ids, pinned).then((count) => { setNotice(`${count} ${count === 1 ? 'item' : 'items'} ${pinned ? 'pinned' : 'unpinned'}.`); setPicked(new Set()); setSelecting(false); }).catch(() => setNotice('That didn’t work.'));
  }

  function undoLastDelete() {
    if (!undoable) return;
    undoDelete(undoable).then((count) => { setUndoable(null); setNotice(`${count} ${count === 1 ? 'item' : 'items'} restored.`); }).catch(() => setNotice('Those items can no longer be restored.'));
  }

  // Context menu: close on outside click, Escape or scroll; focus first item.
  useEffect(() => {
    if (!menu) return;
    menuRef.current?.querySelector<HTMLButtonElement>('button')?.focus();
    const close = (event: Event) => { if (!(event.target instanceof Node && menuRef.current?.contains(event.target))) setMenu(null); };
    const key = (event: KeyboardEvent) => { if (event.key === 'Escape') setMenu(null); };
    window.addEventListener('pointerdown', close);
    window.addEventListener('keydown', key);
    window.addEventListener('scroll', close, true);
    return () => { window.removeEventListener('pointerdown', close); window.removeEventListener('keydown', key); window.removeEventListener('scroll', close, true); };
  }, [menu]);

  function openMenu(event: { clientX: number; clientY: number; target: EventTarget; preventDefault: () => void }) {
    const card = (event.target as HTMLElement).closest<HTMLElement>('.content-card');
    const id = card?.dataset.itemId;
    const item = [...items, ...results].find((candidate) => candidate.id === id);
    if (!card || !item || !desktopHistory || selecting) return;
    event.preventDefault();
    const box = card.getBoundingClientRect();
    const x = event.clientX || box.left + 16;
    const y = event.clientY || box.top + 16;
    setMenu({ item, x: Math.min(x, window.innerWidth - 200), y: Math.min(y, window.innerHeight - 180) });
  }

  function menuAction(action: 'open' | 'copy' | 'paste' | 'pin' | 'delete') {
    if (!menu) return;
    const { item } = menu;
    setMenu(null);
    if (action === 'open') setSelected(item);
    if (action === 'copy') (capture?.private ? copyPrivate(item.id) : copyItem(item.id)).then((ok) => setNotice(ok ? 'Copied.' : 'Couldn’t copy right now.')).catch(() => setNotice('Couldn’t copy right now.'));
    if (action === 'paste') void direct.paste(item.id);
    if (action === 'pin') setPinned(item.id, !item.pinned).then(() => setNotice(item.pinned ? 'Unpinned.' : 'Pinned. This item is always kept.')).catch(() => setNotice('That didn’t work.'));
    if (action === 'delete') deleteItem(item.id).then(() => afterDelete([item.id], 1)).catch(() => setNotice('Couldn’t delete that item.'));
  }

  function moveColumn(id: CategoryId, step: -1 | 1) {
    setExpanded((current) => {
      const from = current.indexOf(id);
      const to = from + step;
      if (from < 0 || to < 0 || to >= current.length) return current;
      const next = [...current];
      next.splice(from, 1);
      next.splice(to, 0, id);
      return next;
    });
    setNotice(`${CATEGORIES[id].label} moved ${step < 0 ? 'left' : 'right'}.`);
  }

  function resizeColumn(id: CategoryId, width: number | null) {
    setWidths((current) => {
      const next = { ...current };
      if (width === null) delete next[id];
      else next[id] = Math.round(Math.min(800, Math.max(200, width)));
      return next;
    });
  }

  function startResize(id: CategoryId, event: ReactPointerEvent<HTMLDivElement>) {
    const column = event.currentTarget.closest<HTMLElement>('.category-column');
    if (!column) return;
    const startX = event.clientX;
    const startWidth = column.getBoundingClientRect().width;
    const handle = event.currentTarget;
    handle.setPointerCapture(event.pointerId);
    const move = (moveEvent: PointerEvent) => resizeColumn(id, startWidth + moveEvent.clientX - startX);
    const end = () => { handle.removeEventListener('pointermove', move); handle.removeEventListener('pointerup', end); };
    handle.addEventListener('pointermove', move);
    handle.addEventListener('pointerup', end);
  }

  function turnOnCapture() {
    setCapture({ enabled: true }).then((value) => {
      setCaptureStatus(value);
      setCaptureEnabled(true);
      setNotice('Capture is on. New copies are saved, encrypted, on this device.');
    }).catch(() => setNotice('Capture could not be turned on.'));
  }

  function togglePause() {
    if (!capture) return;
    const paused = capture.state !== 'paused';
    setCapture({ paused }).then((value) => {
      setCaptureStatus(value);
      setNotice(paused ? 'Capture paused. Nothing is read until you resume.' : 'Capture resumed.');
    }).catch(() => setNotice('That didn’t work.'));
  }

  function togglePrivate() {
    if (!capture) return;
    const next = !capture.private;
    setCapture({ private: next }).then((value) => {
      setCaptureStatus(value);
      setSelected(null);
      setNotice(next ? 'Private session started. Nothing you copy now is saved.' : 'Private session ended. Its copies were forgotten.');
    }).catch(() => setNotice('That didn’t work.'));
  }

  function toggleSamples() {
    const clear = items.length > 0;
    setItems(clear ? [] : SAMPLE_ITEMS);
    setQuery('');
    setSelected(null);
    setNotice(clear ? 'Sample content cleared.' : 'Sample workspace loaded. Your clipboard is untouched.');
  }

  function minimize(id: CategoryId) {
    if (expanded.length <= 1) return;
    setExpanded((current) => current.filter((value) => value !== id));
    setNotice(`${CATEGORIES[id].label} moved to the bottom dock.`);
  }

  function restore(id: CategoryId) {
    setExpanded((current) => [...current, id]);
    setNotice(`${CATEGORIES[id].label} restored to the workspace.`);
  }

  const ThemeIcon = appearance === 'system' ? Monitor : dark ? Moon : Sun;
  return (
    <main className="app-shell" aria-label="Atriveo workspace" onContextMenu={openMenu} onKeyDown={(event) => { if (desktopHistory && !event.repeat && event.key === 'Enter' && (event.metaKey || event.ctrlKey) && !selecting && !(event.target as HTMLElement).closest('input, textarea, select, [role="dialog"]')) { const id = (event.target as HTMLElement).closest<HTMLElement>('.content-card')?.dataset.itemId; if (id || direct.queueing) { event.preventDefault(); void (direct.queueing ? direct.pasteNext() : direct.paste(id!)); } } if ((event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10')) && (event.target as HTMLElement).closest('.content-card')) { const box = (event.target as HTMLElement).getBoundingClientRect(); openMenu({ clientX: box.left + 16, clientY: box.top + 16, target: event.target, preventDefault: () => event.preventDefault() }); } }}>
      <header className="app-chrome">
        <span className="brand"><span className="brand-mark" aria-hidden="true"><span /><span /></span>Atriveo</span>
        <span className="preview-label">Foundation preview</span>
        {desktopHistory && !capture?.private && <span className="collection-view">
          <select aria-label="Show" value={activeCollection ?? ''} onChange={(event) => setActiveCollection(event.target.value || null)}>
            <option value="">All history</option>
            {collectionList.map((c) => <option key={c.id} value={c.id}>{c.name} ({c.count})</option>)}
          </select>
          {activeCollection && <button type="button" className="subtle-button" onClick={() => { const name = collectionList.find((c) => c.id === activeCollection)?.name ?? 'collection'; deleteCollection(activeCollection).then((value) => { setCollectionList(value.collections); setActiveCollection(null); setNotice(`Deleted ${name}. Its items are still in history.`); }).catch(() => setNotice('That didn’t work.')); }}>Delete collection</button>}
        </span>}
        {desktopHistory && !capture?.private && <button type="button" className="sample-toggle" aria-pressed={selecting} onClick={() => { setSelecting(!selecting); setPicked(new Set()); }}>{selecting ? 'Done' : 'Select'}</button>}
        {!desktopHistory && <button type="button" className="sample-toggle" onClick={toggleSamples}>{items.length > 0 ? 'Clear samples' : 'Try sample content'}<span aria-hidden="true">{items.length > 0 ? '↺' : '↗'}</span></button>}
      </header>
      {desktopHistory && !captureEnabled && <section className="capture-intro" aria-label="Start capturing">
        <div><h2>Keep what you copy</h2><p>Atriveo can save what you copy, encrypted, on this device only. Content that password managers mark as private is never saved, and likely secrets are skipped. You can pause at any time.</p></div>
        <button type="button" className="subtle-button" onClick={turnOnCapture}>Turn on capture</button>
      </section>}
      {selecting && <section className="bulk-bar" aria-label="Selected items"><span>{picked.size} selected</span>
        <button type="button" className="subtle-button" disabled={picked.size === 0} onClick={() => bulkPin(true)}>Pin</button>
        <button type="button" className="subtle-button" disabled={picked.size === 0} onClick={() => bulkPin(false)}>Unpin</button>
        <button type="button" className="subtle-button" disabled={picked.size === 0} onClick={startQueue}>Paste in order</button>
        <button type="button" className="subtle-button danger" disabled={picked.size === 0} onClick={bulkDelete}>Delete</button>
      </section>}
      {direct.panels}
      {undoable && <section className="bulk-bar undo-bar" aria-label="Undo delete"><span>{undoable.length === 1 ? 'Item deleted.' : `${undoable.length} items deleted.`} You can undo this for 10 minutes.</span><button type="button" className="subtle-button" onClick={undoLastDelete}>Undo</button></section>}
      {capture?.state === 'storageFull' && <section className="capture-intro" aria-label="Storage full">
        <div><h2>History is full of pinned items</h2><p>New copies aren’t being saved because pinned items alone reach your history limit. Unpin or delete some items, or raise the limit in Settings → Keep history.</p></div>
      </section>}
      {capture?.private && <section className="capture-intro private-banner" aria-label="Private session">
        <div><h2>Private session</h2><p>Nothing you copy now is saved. These items live only in memory and disappear when you end the session or quit Atriveo.</p></div>
      </section>}
      {capture?.state === 'permissionNeeded' && <section className="capture-intro" aria-label="Clipboard permission">
        <div><h2>Clipboard access is needed</h2><p>{capture.platform === 'macos' ? 'Allow Atriveo to read the pasteboard in System Settings → Privacy & Security → Paste from Other Apps. Capture resumes on its own once access is allowed.' : 'The clipboard isn’t available in this session. Capture resumes on its own when it is.'}</p></div>
      </section>}

      <div className="search-toolbar">
        <div className="search-field">
          <Search size={19} strokeWidth={1.6} aria-hidden="true" />
          <input ref={search} type="search" aria-label="Search workspace" placeholder="Search anything in your workspace…" value={query} onChange={(event) => setQuery(event.target.value)} onKeyDown={(event) => { if (event.key === 'Escape') { event.preventDefault(); setQuery(''); } }} autoComplete="off" spellCheck={false} />
          {query ? <button type="button" className="search-clear" aria-label="Clear search" onClick={() => { setQuery(''); search.current?.focus(); }}><X size={15} /></button> : <kbd>{modifier} K</kbd>}
        </div>
        <span className={`capture-status ${statusFailed || capture?.state === 'permissionNeeded' || capture?.state === 'historyUnavailable' ? 'status-unavailable' : ''} ${capture?.state === 'on' ? 'is-capturing' : ''}`} role="status" aria-label="Capture status"><span className="status-dot" />{statusFailed ? 'Status unavailable' : capture ? CAPTURE_LABELS[capture.state] : 'Clipboard access off'}</span>
        {capture && (capture.state === 'on' || capture.state === 'paused') && <button type="button" className="subtle-button pause-button" onClick={togglePause}>{capture.state === 'paused' ? 'Resume' : 'Pause'}</button>}
        {capture && capture.state === 'on' && <button type="button" className={`subtle-button pause-button ${capture.private ? 'is-private' : ''}`} aria-pressed={capture.private} onClick={togglePrivate}>{capture.private ? 'End private session' : 'Private session'}</button>}
        <button type="button" className="icon-button appearance-trigger" aria-label={`Appearance: ${appearance}. Open settings`} onClick={() => setSettingsOpen(true)}><ThemeIcon size={18} strokeWidth={1.6} /></button>
        <button type="button" className="icon-button" aria-label="Workspace settings" onClick={() => setSettingsOpen(true)}><Settings2 size={18} strokeWidth={1.6} /></button>
      </div>

      <section className="workspace-body" aria-label={searching ? 'Search results' : 'Category workspace'}>
        {searching ? <div className="search-results">
          <div className="results-heading"><h1>Search results <span>{results.length}</span></h1><span>{searchCategory ? `In ${CATEGORIES[searchCategory].label}` : 'Across all categories'}</span></div>
          <div className="search-filters" role="radiogroup" aria-label="Search in">{([null, ...CATEGORY_IDS] as const).map((id) => <button type="button" role="radio" key={id ?? 'all'} aria-checked={searchCategory === id} className={`filter-chip ${searchCategory === id ? 'is-selected' : ''}`} onClick={() => setSearchCategory(id)}>{id ? CATEGORIES[id].label : 'All'}</button>)}</div>
          {results.length > 0 ? <div className="results-list">{results.map((item) => <ItemCard key={item.id} item={item} onOpen={openOrPick} selected={selecting ? picked.has(item.id) : undefined} compact />)}</div> : <div className="empty-search"><Search size={28} strokeWidth={1.2} /><h2>No matches this time</h2><p>{items.length > 0 ? 'Try a different word or a shorter search.' : 'Try the sample workspace to explore search.'}</p>{items.length === 0 && !desktopHistory && <button type="button" className="subtle-button" onClick={toggleSamples}>Load sample workspace</button>}</div>}
        </div> : <div className="columns" onKeyDown={moveBetweenCards} style={{ gridTemplateColumns: expanded.map((id) => (widths[id] ? `${widths[id]}px` : 'minmax(246px, 1fr)')).join(' '), minWidth: expanded.reduce((sum, id) => sum + (widths[id] ?? 246), 0) + (expanded.length - 1) * 16 }}>
          {expanded.map((id) => {
            const Icon = ICONS[id];
            const categoryItems = items.filter((item) => item.category === id);
            return <section className="category-column" aria-label={`${CATEGORIES[id].label} category`} key={id}>
              <div className="column-resize" role="separator" aria-orientation="vertical" aria-label={`Resize ${CATEGORIES[id].label} column`} aria-valuemin={200} aria-valuemax={800} aria-valuenow={widths[id] ?? 246} tabIndex={0} title="Drag to resize · double-click to reset" onPointerDown={(event) => startResize(id, event)} onDoubleClick={() => resizeColumn(id, null)} onKeyDown={(event) => { if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') { event.preventDefault(); resizeColumn(id, (widths[id] ?? 246) + (event.key === 'ArrowRight' ? 20 : -20)); } if (event.key === 'Enter' || event.key === 'Delete') { event.preventDefault(); resizeColumn(id, null); } }} />
              <header className="column-heading"><h2><Icon size={18} strokeWidth={1.6} /><span>{CATEGORIES[id].label}</span><span className="item-count">{categoryItems.length}</span></h2><span className="column-move"><button type="button" className="minimize-button" aria-label={`Move ${CATEGORIES[id].label} left`} disabled={expanded.indexOf(id) === 0} onClick={() => moveColumn(id, -1)}>‹</button><button type="button" className="minimize-button" aria-label={`Move ${CATEGORIES[id].label} right`} disabled={expanded.indexOf(id) === expanded.length - 1} onClick={() => moveColumn(id, 1)}>›</button></span><button type="button" className="minimize-button" aria-label={`Minimize ${CATEGORIES[id].label} category`} title={expanded.length === 1 ? 'Keep at least one category open' : `Minimize ${CATEGORIES[id].label}`} disabled={expanded.length === 1} onClick={() => minimize(id)}><Minus size={16} /></button></header>
              <div className="column-stack" tabIndex={0} aria-label={`Scrollable ${CATEGORIES[id].label} cards`}>
                {categoryItems.length > 0 ? categoryItems.map((item) => <ItemCard item={item} key={item.id} onOpen={openOrPick} selected={selecting ? picked.has(item.id) : undefined} />) : <div className="empty-column"><span className="empty-icon"><Icon size={24} strokeWidth={1.1} /></span><h3>{id === 'text' ? 'Room for your next thought' : `No ${CATEGORIES[id].label.toLowerCase()} yet`}</h3><p>{CATEGORIES[id].hint}</p>{id === 'text' && !desktopHistory && <button type="button" className="subtle-button" onClick={toggleSamples}>Explore with samples <Plus size={13} /></button>}</div>}
              </div>
            </section>;
          })}
        </div>}
      </section>

      <section className="category-dock" aria-label="Minimized categories">
        <span className="dock-label">Hidden</span>
        <div className="dock-items">
          {hidden.map((id) => { const Icon = ICONS[id]; return <button type="button" className="dock-item" key={id} aria-label={`Restore ${CATEGORIES[id].label} category`} onClick={() => restore(id)}><Icon size={18} strokeWidth={1.5} /><span>{CATEGORIES[id].label}</span><Plus className="dock-restore" size={12} /></button>; })}
          <button type="button" className="dock-item vault-item" disabled aria-label="Password vault unavailable; future release"><LockKeyhole size={18} strokeWidth={1.5} /><span>Vault</span><span className="later-label">Later</span></button>
        </div>
        <span className="local-status"><ShieldCheck size={14} strokeWidth={1.5} />Local only</span>
      </section>
      {menu && <div ref={menuRef} role="menu" aria-label={`Actions for ${menu.item.title}`} className="context-menu" style={{ left: menu.x, top: menu.y }} onKeyDown={(event) => {
        const buttons = [...(menuRef.current?.querySelectorAll<HTMLButtonElement>('button') ?? [])];
        const at = buttons.indexOf(document.activeElement as HTMLButtonElement);
        if (event.key === 'ArrowDown') { event.preventDefault(); buttons[(at + 1) % buttons.length]?.focus(); }
        if (event.key === 'ArrowUp') { event.preventDefault(); buttons[(at - 1 + buttons.length) % buttons.length]?.focus(); }
      }}>
        <button type="button" role="menuitem" onClick={() => menuAction('open')}>Open</button>
        <button type="button" role="menuitem" onClick={() => menuAction('copy')}>Copy</button>
        {direct.target && <button type="button" role="menuitem" onClick={() => menuAction('paste')}>Paste into {direct.target.name}</button>}
        {!capture?.private && <button type="button" role="menuitem" onClick={() => menuAction('pin')}>{menu.item.pinned ? 'Unpin' : 'Pin'}</button>}
        {!capture?.private && <button type="button" role="menuitem" className="danger" onClick={() => menuAction('delete')}>Delete</button>}
      </div>}
      <span role="status" className="sr-only">{notice}</span>

      {selected && <Dialog title={selected.title} onClose={() => setSelected(null)} className="detail-dialog"><span className="detail-category">{CATEGORIES[selected.category].label} · {desktopHistory ? selected.meta : 'Sample content'}</span>{selected.artwork && <div className="detail-artwork"><Artwork kind={selected.artwork} /></div>}{selected.swatch && <div className="detail-swatch" style={{ backgroundColor: selected.swatch }} />}{selected.category === 'code' && (() => { const code = detail?.text ?? selected.content; const language = detectLanguage(code); return <p className="content-facts" aria-label="Code details">{language ?? 'Code'} · {lineCount(code)} {lineCount(code) === 1 ? 'line' : 'lines'}</p>; })()}{selected.category === 'links' && (() => { const link = linkDetails(detail?.text ?? selected.content); return link ? <dl className="link-facts" aria-label="Link details"><div><dt>Site</dt><dd>{link.host}</dd></div>{link.path && <div><dt>Path</dt><dd>{link.path}</dd></div>}{!link.secure && <p className="link-warning">This link isn’t secure (it doesn’t use HTTPS).</p>}<p className="dialog-note">Atriveo never opens or fetches links by itself.</p></dl> : null; })()}{selected.category === 'colors' && (() => { const color = parseColor(detail?.text ?? selected.content); return color ? <dl className="color-formats" aria-label="Color formats">{colorFormats(color).map((f) => <div key={f.label}><dt>{f.label}</dt><dd>{f.value}</dd></div>)}</dl> : null; })()}{desktopHistory && selected.category === 'files' && fileRefs && fileRefs.length > 0 && <ul className="file-refs" aria-label="Referenced files">{fileRefs.map((file, index) => <li key={`${file.folder}/${file.name}/${index}`}><span className="file-name">{file.name}</span><span className="file-folder">{file.folder}</span><span className={`file-state file-${file.availability}`}>{file.availability === 'available' ? 'Available' : file.availability === 'missing' ? 'Moved or deleted' : 'Not checked (network or removable drive)'}</span></li>)}</ul>}{desktopHistory && selected.category === 'images' && <div className="detail-preview">{preview?.dataUrl ? <img src={preview.dataUrl} alt="Preview of the copied image" /> : <p className="dialog-note">{preview === null ? 'Preparing preview…' : preview.reason === 'unavailableOnPlatform' ? 'Image previews aren’t available on this system yet. The image is stored safely.' : preview.reason === 'unsupportedFormat' ? 'This image format can’t be previewed yet.' : preview.reason === 'tooLarge' ? 'This image is too large to preview.' : 'A preview couldn’t be made for this image.'}</p>}</div>}
      {draft !== null ? <div className="edit-area"><textarea aria-label="Edit text" dir="auto" value={draft} onChange={(event) => setDraft(event.target.value)} rows={8} spellCheck={selected.category !== 'code'} /><div className="detail-actions"><button type="button" className="subtle-button" onClick={() => setDraft(null)}>Cancel</button><button type="button" className="subtle-button" disabled={!draft.trim()} onClick={saveDraft}>Save edit</button></div></div> : <pre dir="auto" className={`detail-content ${selected.category === 'code' ? 'code-content' : ''}`}>{desktopHistory ? (detail?.text ?? (detail ? 'This item has no text to show yet.' : 'Loading…')) : selected.content}</pre>}{desktopHistory ? <div className="detail-actions">
        {detail?.truncated && <p className="dialog-note">Showing the first 256 KB.</p>}
        <button type="button" className="subtle-button" disabled={!detail?.text} onClick={() => (capture?.private ? copyPrivate(selected.id) : copyItem(selected.id)).then((ok) => setNotice(ok ? 'Copied.' : 'Couldn’t copy right now.')).catch(() => setNotice('Couldn’t copy right now.'))}>Copy</button>
        {direct.target && <button type="button" className="subtle-button" disabled={!detail?.text} onClick={() => { const { id } = selected; setSelected(null); void direct.paste(id); }}>Paste into {direct.target.name}</button>}
        {!capture?.private && draft === null && detail?.text && ['text', 'code', 'links', 'snippets', 'colors'].includes(selected.category) && <button type="button" className="subtle-button" onClick={() => setDraft(detail.text ?? '')}>Edit</button>}
        {!capture?.private && <fieldset className="item-collections"><legend>Collections</legend>
          {collectionList.map((c) => <label key={c.id}><input type="checkbox" checked={itemCollections.includes(c.id)} onChange={(event) => { const member = event.target.checked; setInCollection(c.id, [selected.id], member).then(() => { setItemCollections((current) => member ? [...current, c.id] : current.filter((id) => id !== c.id)); setNotice(member ? `Added to ${c.name}. Items in collections are always kept.` : `Removed from ${c.name}.`); }).catch(() => setNotice('That didn’t work.')); }} />{c.name}</label>)}
          <form onSubmit={(event) => { event.preventDefault(); const name = newCollection.trim(); if (!name) return; createCollection(name).then((value) => { setCollectionList(value.collections); setNewCollection(''); const made = value.collections.find((c) => c.name.toLowerCase() === name.toLowerCase()); if (made) return setInCollection(made.id, [selected.id], true).then(() => { setItemCollections((current) => [...current, made.id]); setNotice(`Created ${made.name} and added this item.`); }); return undefined; }).catch(() => setNotice('Use a new name of up to 60 characters.')); }}>
            <input aria-label="New collection name" placeholder="New collection…" value={newCollection} maxLength={60} onChange={(event) => setNewCollection(event.target.value)} />
            <button type="submit" className="subtle-button">Add</button>
          </form>
        </fieldset>}
        {!capture?.private && <label className="move-to"><span className="sr-only">Move to category</span><select aria-label="Move to category" value={selected.category} onChange={(event) => { const category = event.target.value as CategoryId; updateItem(selected.id, { category }).then(() => { setSelected({ ...selected, category }); setNotice(`Moved to ${CATEGORIES[category].label}.`); }).catch(() => setNotice('That didn’t work.')); }}>{CATEGORY_IDS.map((id) => <option key={id} value={id}>{CATEGORIES[id].label}</option>)}</select></label>}
        {!capture?.private && <button type="button" className="subtle-button" aria-pressed={selected.permanent === true} onClick={() => { const permanent = !selected.permanent; updateItem(selected.id, permanent ? { category: 'snippets', permanent } : { permanent }).then(() => { setSelected({ ...selected, permanent, category: permanent ? 'snippets' : selected.category }); setNotice(permanent ? 'Saved as a permanent snippet.' : 'No longer a permanent snippet.'); }).catch(() => setNotice('That didn’t work.')); }}>{selected.permanent ? 'Remove from snippets' : 'Save as snippet'}</button>}
        {!capture?.private && <button type="button" className="subtle-button" aria-pressed={selected.pinned === true} onClick={() => { const next = !selected.pinned; setPinned(selected.id, next).then(() => { setSelected({ ...selected, pinned: next }); setNotice(next ? 'Pinned. This item is always kept.' : 'Unpinned.'); }).catch(() => setNotice('That didn’t work.')); }}>{selected.pinned ? 'Unpin' : 'Pin'}</button>}
        {!capture?.private && <button type="button" className="subtle-button danger" onClick={() => deleteItem(selected.id).then(() => { const ids = [selected.id]; setSelected(null); afterDelete(ids, 1); }).catch(() => setNotice('Couldn’t delete that item.'))}>Delete</button>}
      </div> : <p className="dialog-note">Read-only sample. Nothing is copied, opened, or saved.</p>}</Dialog>}

      {settingsOpen && <Dialog title="Workspace settings" onClose={() => setSettingsOpen(false)}>
        <section className="settings-section"><h3>Appearance</h3><p>A softer space, day or night.</p><div className="appearance-options" role="radiogroup" aria-label="Appearance">{(['light', 'dark', 'system'] as const).map((value) => { const Icon = value === 'light' ? Sun : value === 'dark' ? Moon : Monitor; return <button type="button" role="radio" aria-checked={appearance === value} tabIndex={appearance === value ? 0 : -1} className={appearance === value ? 'is-selected' : ''} key={value} onClick={() => setAppearance(value)} onKeyDown={(event) => {
          const values: Appearance[] = ['light', 'dark', 'system'];
          const current = values.indexOf(value);
          const next = event.key === 'Home' ? 0 : event.key === 'End' ? 2 : ['ArrowRight', 'ArrowDown'].includes(event.key) ? (current + 1) % 3 : ['ArrowLeft', 'ArrowUp'].includes(event.key) ? (current + 2) % 3 : -1;
          if (next < 0) return;
          event.preventDefault();
          const nextValue = values[next];
          if (nextValue) setAppearance(nextValue);
          (event.currentTarget.parentElement?.children[next] as HTMLButtonElement | undefined)?.focus();
        }}><Icon size={20} strokeWidth={1.5} /><span>{value.slice(0, 1).toUpperCase() + value.slice(1)}</span></button>; })}</div></section>
        <section className="settings-section shortcut-section"><div><h3>Find your way</h3><p>Search while the workspace is focused.</p></div><kbd>{modifier === '⌘' ? <Command size={12} /> : 'Ctrl'} K</kbd></section>
        {desktopHistory && shortcut && <section className="settings-section summon-section" aria-label="Open Atriveo from anywhere"><div><h3>Open Atriveo from anywhere</h3><p id="summon-hint">{recording ? 'Press the keys you want, or Escape to cancel.' : shortcut.shortcut ? (shortcut.active ? 'Press it in any app to bring Atriveo forward, and again to hide it.' : 'Another app is using this shortcut right now, so it isn’t working.') : 'Choose a shortcut to bring Atriveo forward from any app.'}</p>{shortcut.problem && <p className="connection-note" role="alert">{SHORTCUT_PROBLEMS[shortcut.problem](status?.platform === 'macos')}</p>}</div>
          <div className="summon-actions"><button type="button" className="subtle-button" aria-describedby="summon-hint" aria-pressed={recording} onClick={() => setRecording(!recording)} onKeyDown={recordShortcut}>{recording ? 'Press keys…' : shortcut.shortcut ? shortcutLabel(shortcut.shortcut, status?.platform === 'macos') : 'Choose shortcut'}</button>{shortcut.shortcut && !recording && <button type="button" className="subtle-button" onClick={() => changeShortcut(null)}>Turn off</button>}</div></section>}
        {desktopHistory && login && <section className="settings-section background-section" aria-label="Open at login"><div><h3>Open at login</h3><p id="login-hint">{login.available ? (keepRunning ? `Atriveo starts quietly in the ${status?.platform === 'macos' ? 'menu bar' : 'system tray'} when you log in.` : 'Atriveo opens when you log in.') : 'Your system didn’t allow this change.'}</p></div><label className="switch"><input type="checkbox" role="switch" checked={login.enabled} aria-describedby="login-hint" onChange={(event) => toggleLogin(event.target.checked)} /><span aria-hidden="true" /><span className="sr-only">Open Atriveo at login</span></label></section>}
        {settingsLoaded && <section className="settings-section background-section"><div><h3>When the window closes</h3><p id="keep-running-hint">{status?.platform === 'macos' ? 'Atriveo stays in the menu bar and Dock. Quit from the menu bar icon or with ⌘ Q.' : 'Atriveo stays in the system tray. Quit from the tray icon menu.'}</p></div><label className="switch"><input type="checkbox" role="switch" checked={keepRunning} aria-describedby="keep-running-hint" onChange={(event) => setKeepRunning(event.target.checked)} /><span aria-hidden="true" /><span className="sr-only">Keep Atriveo running in the background</span></label></section>}
        {history && (() => {
          const recoverable = history.health === 'keysMissing' || history.health === 'damaged';
          const deletable = (history.health === 'ready' || history.health === 'created') && (history.itemCount ?? 0) > 0;
          const act = (action: () => Promise<HistoryStatus>, done: string) => {
            setHistoryBusy(true);
            action().then((value) => { setHistory(value); setNotice(done); }).catch(() => setNotice('That didn’t work. Nothing was changed.')).finally(() => { setHistoryBusy(false); setHistoryConfirm(false); });
          };
          return <section className="settings-section history-section" aria-label="History storage"><div><h3>History</h3><p>{historyText(history)}</p>
            {historyConfirm && <p className="history-warning">{recoverable ? 'The unreadable history moves to a recovery folder. Nothing is deleted.' : `Every saved item and attachment will be permanently deleted from this device${history.otherHistory ? ', including the other history kept from before a restore' : ''}. Backup files you saved are not deleted.`}</p>}</div>
            {(deletable || recoverable) && <div className="history-actions">{historyConfirm ? <>
              <button type="button" className="subtle-button" onClick={() => setHistoryConfirm(false)} disabled={historyBusy}>Cancel</button>
              <button type="button" className="subtle-button danger" disabled={historyBusy} onClick={() => recoverable ? act(setAsideHistory, 'Old history set aside. A new history has started.') : act(deleteAllHistory, 'All history deleted.')}>{recoverable ? 'Set aside' : 'Delete everything'}</button>
            </> : <button type="button" className="subtle-button" onClick={() => setHistoryConfirm(true)}>{recoverable ? 'Set aside and start fresh' : 'Delete all history'}</button>}</div>}
          </section>;
        })()}
        {history && <BackupSection history={history} onStatus={setHistory} onReplaced={() => { setSelected(null); setUndoable(null); setPicked(new Set()); setActiveCollection(null); setHistoryEpoch((epoch) => epoch + 1); }} />}
        {settingsLoaded && <section className="settings-section presets-section" aria-label="Layouts"><h3>Layouts</h3>
          <p>Save the current columns, their order and widths, and switch back any time.</p>
          {presets.length > 0 && <ul className="exclusion-list">{presets.map((preset) => <li key={preset.name}><span>{preset.name} <small>· {preset.expandedCategories.map((id) => CATEGORIES[id].label).join(', ')}</small></span>
            <span><button type="button" className="subtle-button" onClick={() => { setExpanded(preset.expandedCategories); setWidths(preset.columnWidths); setNotice(`Layout “${preset.name}” applied.`); }}>Apply</button>
            <button type="button" className="icon-button" aria-label={`Delete layout ${preset.name}`} onClick={() => setPresets((current) => current.filter((p) => p !== preset))}><X size={14} /></button></span></li>)}</ul>}
          <form className="exclusion-add" onSubmit={(event) => { event.preventDefault(); const name = presetName.trim(); if (!name || name.length > 40) return; if (presets.length >= 10) { setNotice('You can keep up to 10 layouts.'); return; } setPresets((current) => [...current.filter((p) => p.name.toLowerCase() !== name.toLowerCase()), { name, expandedCategories: [...expanded], columnWidths: { ...widths } }]); setPresetName(''); setNotice(`Layout “${name}” saved.`); }}>
            <input aria-label="Layout name" placeholder="Name this layout" value={presetName} maxLength={40} onChange={(event) => setPresetName(event.target.value)} />
            <button type="submit" className="subtle-button">Save current layout</button>
          </form>
        </section>}
        {desktopHistory && retention && <section className="settings-section retention-section" aria-label="Keep history"><h3>Keep history</h3>
          <p>Older items are removed automatically. Pinned items are always kept.</p>
          <div className="retention-controls">
            {([['maxDays', 'For', KEEP_DAYS], ['maxItems', 'Up to', KEEP_ITEMS], ['maxBytes', 'Using at most', KEEP_BYTES]] as const).map(([key, label, options]) => <label key={key}><span>{label}</span>
              <select aria-label={`Keep history: ${label}`} value={retention[key]} onChange={(event) => { const next = { ...retention, [key]: Number(event.target.value) }; saveRetention(next).then((value) => { setRetention(value); setNotice('History limits updated.'); }).catch(() => setNotice('Those limits couldn’t be saved.')); }}>
                {options.some(([value]) => value === retention[key]) ? null : <option value={retention[key]}>Custom</option>}
                {options.map(([value, text]) => <option key={value} value={value}>{text}</option>)}
              </select></label>)}
          </div>
        </section>}
        {desktopHistory && exclusions && <section className="settings-section exclusions-section" aria-label="Never capture from"><h3>Never capture from</h3>
          <p>Copies made while these apps are in front are never saved. This is best effort: the app in front is not always the one that copied.</p>
          {exclusions.apps.length > 0 ? <ul className="exclusion-list">{exclusions.apps.map((app) => <li key={app}><span>{app}</span><button type="button" className="icon-button" aria-label={`Stop excluding ${app}`} onClick={() => setExclusion(app, false).then(setExclusions).catch(() => setNotice('That didn’t work.'))}><X size={14} /></button></li>)}</ul> : <p className="muted-note">No apps excluded yet.</p>}
          {exclusions.recentSources.filter((app) => !exclusions.apps.some((known) => known.toLowerCase() === app.toLowerCase())).length > 0 && <div className="exclusion-suggestions"><span>Recently copied from:</span>{exclusions.recentSources.filter((app) => !exclusions.apps.some((known) => known.toLowerCase() === app.toLowerCase())).map((app) => <button type="button" className="subtle-button" key={app} onClick={() => setExclusion(app, true).then((value) => { setExclusions(value); setNotice(`${app} excluded.`); }).catch(() => setNotice('That didn’t work.'))}>Exclude {app}</button>)}</div>}
          <form className="exclusion-add" onSubmit={(event) => { event.preventDefault(); const app = newExclusion.trim(); if (!app) return; setExclusion(app, true).then((value) => { setExclusions(value); setNewExclusion(''); setNotice(`${app} excluded.`); }).catch(() => setNotice('Use an app ID like com.example.app or an executable like App.exe.')); }}>
            <input aria-label="App to exclude" placeholder={status?.platform === 'windows' ? 'App.exe' : 'com.example.app'} value={newExclusion} onChange={(event) => setNewExclusion(event.target.value)} maxLength={200} />
            <button type="submit" className="subtle-button">Exclude</button>
          </form>
        </section>}
        <section className="foundation-note"><ShieldCheck size={18} strokeWidth={1.5} /><div><h3>{desktopHistory ? 'Your history stays on this device' : 'Your clipboard is untouched'}</h3><p>{desktopHistory ? 'Copies are saved only while capture is on, always encrypted, and never sent anywhere.' : 'This foundation uses optional sample content. Clipboard access and external processing are off.'} {STORAGE_NOTES[storage]}</p>{statusFailed && <p className="connection-note">Native status could not be verified. No additional access has been enabled.</p>}</div></section>
        <div className="settings-footer"><span>Atriveo {status?.appVersion ?? '0.1.0'}</span><span>Foundation preview</span></div>
      </Dialog>}
    </main>
  );
}

export default App;
