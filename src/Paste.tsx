import { useCallback, useEffect, useRef, useState } from 'react';
import { copyItem, pasteItem, pasteTarget, type PasteProblem, type PasteStatus } from './foundation';

export interface QueueItem { id: string; title: string }

interface Queue {
  items: QueueItem[];
  total: number;
  /** The app this queue is pasting into, once the first item went there. */
  app: { key: string; name: string } | null;
}

function explain(problem: PasteProblem, name: string, copied: boolean): string {
  const clipboard = copied ? ' The item is on your clipboard.' : '';
  switch (problem) {
    case 'permissionNeeded': return 'Pasting needs Accessibility access first.';
    case 'noTarget': return `${name || 'That app'} isn’t available any more. Open the app you want, then come back.`;
    case 'targetChanged': return 'You used another app in the meantime, so nothing was pasted. Check the app name and try again.';
    case 'notAllowed': return `Windows doesn’t let Atriveo type into ${name}, usually because it runs as administrator. Use Copy instead.`;
    case 'keysHeld': return `Some keys were still pressed, so nothing was pasted.${clipboard}`;
    case 'notInFront': return `${name} didn’t come to the front, so nothing was pasted.${clipboard}`;
    case 'clipboardChanged': return 'Something else was copied at the same moment, so nothing was pasted.';
    case 'failed': return `Nothing was pasted.${clipboard}`;
  }
}

/** Direct paste and the paste queue. `enabled` only in the desktop app. */
export function usePaste(enabled: boolean, isPrivate: boolean, history: number, onNotice: (text: string) => void) {
  const [status, setStatus] = useState<PasteStatus | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const [queue, setQueue] = useState<Queue | null>(null);
  const busy = useRef(false);

  const refresh = useCallback(() => {
    pasteTarget().then((next) => { setStatus(next); if (next.permitted) setAsking(false); }).catch(() => setStatus(null));
  }, []);
  // The target can only change while another app is in front.
  useEffect(() => {
    if (!enabled) { setStatus(null); return; }
    refresh();
    window.addEventListener('focus', refresh);
    return () => window.removeEventListener('focus', refresh);
  }, [enabled, refresh]);
  // A queue never outlives the history or private session it came from.
  useEffect(() => { setQueue(null); setProblem(null); }, [enabled, isPrivate, history]);

  const target = enabled ? status?.target ?? null : null;

  async function paste(id: string): Promise<boolean> {
    if (busy.current) return false;
    setProblem(null);
    if (!target) { setProblem('Open the app you want to paste into, then come back.'); return false; }
    if (status && !status.permitted) { setAsking(true); return false; }
    busy.current = true;
    try {
      const result = await pasteItem(id, target.token, isPrivate);
      if (!result.problem) { onNotice(`Sent to ${target.name}.`); return true; }
      if (result.problem === 'permissionNeeded') setAsking(true);
      else setProblem(explain(result.problem, target.name, result.copied));
    } catch {
      setProblem('This item can’t be pasted. It may be gone, or have no text.');
    } finally {
      busy.current = false;
      refresh();
    }
    return false;
  }

  /** Remove the first queued item once it has been used. */
  function advance(app?: Queue['app']) {
    if (queue && queue.items.length <= 1) onNotice('Paste queue finished.');
    setQueue((current) => (current && current.items.length > 1 ? { ...current, items: current.items.slice(1), app: app ?? current.app } : null));
  }

  async function pasteNext() {
    const next = queue?.items[0];
    if (!next || !target) return;
    const app = { key: target.app, name: target.name };
    if (queue.app && queue.app.key !== app.key) return;
    if (await paste(next.id)) advance(app);
  }

  async function copyNext() {
    const next = queue?.items[0];
    if (!next) return;
    setProblem(null);
    const ok = await copyItem(next.id).catch(() => false);
    if (ok) { onNotice('Copied.'); advance(); } else setProblem('Couldn’t copy right now.');
  }

  function allow() {
    pasteTarget(true).then((next) => { setStatus(next); if (next.permitted) setAsking(false); }).catch(() => setProblem('Couldn’t open the permission request.'));
  }

  return {
    target,
    paste,
    pasteNext,
    queueing: queue !== null,
    start: (items: QueueItem[]) => { setProblem(null); setQueue(items.length > 0 ? { items, total: items.length, app: null } : null); },
    panels: enabled ? <>
      {asking && <section className="capture-intro" aria-label="Permission to paste">
        <div><h2>Let Atriveo paste for you</h2><p>To press ⌘V in the app you came from, Atriveo needs Accessibility access in System Settings → Privacy &amp; Security. It is used only when you choose Paste. Copying works without it.</p></div>
        <div className="paste-actions"><button type="button" className="subtle-button" onClick={() => setAsking(false)}>Not now</button><button type="button" className="subtle-button" onClick={allow}>Allow…</button></div>
      </section>}
      {problem && <section className="bulk-bar" aria-label="Paste problem"><span role="alert">{problem}</span><button type="button" className="subtle-button" onClick={() => setProblem(null)}>Dismiss</button></section>}
      {queue && (() => {
        const moved = queue.app && target && queue.app.key !== target.app;
        return <section className="bulk-bar paste-queue" aria-label="Paste queue">
          <div className="paste-list"><strong>{queue.total - queue.items.length + 1} of {queue.total}</strong>
            <ol start={queue.total - queue.items.length + 1}>{queue.items.slice(0, 5).map((item, index) => <li key={`${item.id}-${index}`} aria-current={index === 0 ? 'step' : undefined} dir="auto">{item.title}</li>)}</ol>
            {queue.items.length > 5 && <small>and {queue.items.length - 5} more</small>}
            {moved && <p>Paused: this queue was going to {queue.app?.name}, but you were just in {target.name}.</p>}
            {!target && <p>Open the app you want to paste into, then come back.</p>}
          </div>
          {moved
            ? <button type="button" className="subtle-button" onClick={() => setQueue({ ...queue, app: { key: target.app, name: target.name } })}>Continue in {target.name}</button>
            : <button type="button" className="subtle-button" disabled={!target} onClick={pasteNext}>Paste next{target ? ` into ${target.name}` : ''}</button>}
          <button type="button" className="subtle-button" onClick={copyNext}>Copy next</button>
          <button type="button" className="subtle-button" onClick={() => advance()}>Skip</button>
          <button type="button" className="subtle-button" onClick={() => setQueue(null)}>Cancel queue</button>
        </section>;
      })()}
    </> : null,
  };
}
