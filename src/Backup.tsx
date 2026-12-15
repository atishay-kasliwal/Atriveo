import { useId, useRef, useState, type FormEvent } from 'react';
import { createBackup, otherHistory, restoreBackup, type BackupProblem, type HistoryStatus } from './foundation';

const MIN_CHARACTERS = 12;

const PROBLEMS: Record<Exclude<BackupProblem, 'cancelled'>, string> = {
  busy: 'Another backup or restore is still running. Try again when it finishes.',
  weakPassphrase: `Use a passphrase of at least ${MIN_CHARACTERS} characters.`,
  wrongPassphrase: 'That passphrase doesn’t open this backup. Nothing was changed.',
  notABackup: 'That file isn’t an Atriveo backup. Nothing was changed.',
  newerVersion: 'That backup needs a newer version of Atriveo. Nothing was changed.',
  damaged: 'That backup is damaged or incomplete, so it wasn’t used. Nothing was changed.',
  historyChanged: 'The backup stopped because history was deleted or a private session started. No file was saved.',
  failed: 'That didn’t work. Check that there is enough free space and try again. Your history wasn’t changed.',
};

const count = (n: number, one: string, many: string) => `${n.toLocaleString()} ${n === 1 ? one : many}`;

type Mode = 'idle' | 'create' | 'restore';

/** Encrypted backup and restore (#59). The core shows the file dialogs; this view never sees a path. */
export function BackupSection({ history, onReplaced, onStatus }: {
  history: HistoryStatus;
  /** A different history is now in use: reload everything shown from it. */
  onReplaced: () => void;
  onStatus: (status: HistoryStatus) => void;
}) {
  const [mode, setMode] = useState<Mode>('idle');
  const [passphrase, setPassphrase] = useState('');
  const [repeated, setRepeated] = useState('');
  const [shown, setShown] = useState(false);
  const [busy, setBusy] = useState(false);
  const [removing, setRemoving] = useState(false);
  const [message, setMessage] = useState<{ text: string; warning: boolean } | null>(null);
  const field = useRef<HTMLInputElement>(null);
  const hint = useId();

  const open = history.health === 'ready' || history.health === 'created';
  const restorable = open || history.health === 'keysMissing' || history.health === 'damaged';
  // The same passphrase can be typed as different characters on macOS and
  // Windows (é as one character or two), so use one form everywhere.
  const normalized = passphrase.normalize('NFKC');
  const longEnough = [...normalized].length >= MIN_CHARACTERS;
  const matches = normalized === repeated.normalize('NFKC');

  function show(next: Mode) {
    setMode(next);
    setPassphrase('');
    setRepeated('');
    setShown(false);
    setRemoving(false);
    setMessage(null);
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    const restoring = mode === 'restore';
    if (busy || !normalized || (!restoring && (!longEnough || !matches))) return;
    setBusy(true);
    setMessage(null);
    try {
      const result = restoring ? await restoreBackup(normalized) : await createBackup(normalized);
      if (result.problem === 'cancelled') return;
      if (result.problem) {
        setMessage({ text: PROBLEMS[result.problem], warning: true });
        if (result.problem === 'wrongPassphrase') field.current?.select();
        return;
      }
      show('idle');
      const missing = result.unavailable > 0
        ? ` ${count(result.unavailable, 'attachment was', 'attachments were')} already missing or damaged and couldn’t be included.`
        : '';
      const lifted = result.limitsLifted ? ' Some items are older or larger than your history limits allow, so those limits were lifted to keep them.' : '';
      setMessage({
        text: restoring
          ? `Restored ${count(result.items, 'item', 'items')}.${missing}${lifted}`
          : `Backed up ${count(result.items, 'item', 'items')}. Keep the passphrase somewhere safe.${missing}`,
        warning: result.unavailable > 0,
      });
      if (restoring) onReplaced();
    } catch {
      setMessage({ text: PROBLEMS.failed, warning: true });
    } finally {
      setBusy(false);
    }
  }

  async function change(action: 'switch-history' | 'remove-other-history') {
    setBusy(true);
    setMessage(null);
    try {
      onStatus(await otherHistory(action));
      setRemoving(false);
      if (action === 'switch-history') onReplaced();
      setMessage({ text: action === 'switch-history' ? 'Switched to your other history.' : 'Your other history was deleted.', warning: false });
    } catch {
      setMessage({ text: action === 'switch-history' ? 'Your other history can’t be opened, so nothing was changed.' : 'Your other history couldn’t be deleted completely. Try again.', warning: true });
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="settings-section backup-section" aria-label="Backup" aria-busy={busy}>
      <h3>Backup</h3>
      <p>Save your whole history to one encrypted file, or restore it on this or another computer.</p>

      {mode === 'idle' && (
        <div className="backup-actions">
          <button type="button" className="subtle-button" disabled={!open || busy} onClick={() => show('create')}>Back up…</button>
          <button type="button" className="subtle-button" disabled={!restorable || busy} onClick={() => show('restore')}>Restore…</button>
        </div>
      )}

      {mode !== 'idle' && (
        <form className="backup-form" aria-label={mode === 'create' ? 'Back up' : 'Restore'} onSubmit={submit}>
          <p id={hint}>{mode === 'create'
            ? `Choose a passphrase of at least ${MIN_CHARACTERS} characters. Without it nobody can open the backup, and Atriveo can’t recover it.`
            : `The backup replaces the history you see now. Your current history stays on this device so you can switch back.${history.otherHistory ? ' The other history you kept from an earlier restore will be deleted.' : ''}`}</p>
          <label>Passphrase
            <input ref={field} type={shown ? 'text' : 'password'} value={passphrase} maxLength={256} autoFocus required disabled={busy} autoComplete="off" autoCapitalize="none" spellCheck={false} aria-describedby={hint} onChange={(event) => setPassphrase(event.target.value)} />
          </label>
          {mode === 'create' && (
            <label>Repeat passphrase
              <input type={shown ? 'text' : 'password'} value={repeated} maxLength={256} required disabled={busy} autoComplete="off" autoCapitalize="none" spellCheck={false} aria-invalid={repeated !== '' && !matches} onChange={(event) => setRepeated(event.target.value)} />
            </label>
          )}
          <label className="backup-show"><input type="checkbox" checked={shown} onChange={(event) => setShown(event.target.checked)} />Show passphrase</label>
          {mode === 'create' && repeated !== '' && !matches && <p className="history-warning">The passphrases don’t match yet.</p>}
          <div className="backup-actions">
            <button type="button" className="subtle-button" disabled={busy} onClick={() => show('idle')}>Cancel</button>
            <button type="submit" className="subtle-button" disabled={busy || !normalized || (mode === 'create' && (!longEnough || !matches))}>
              {busy ? (mode === 'create' ? 'Backing up…' : 'Restoring…') : mode === 'create' ? 'Choose where to save…' : 'Choose backup…'}
            </button>
          </div>
        </form>
      )}

      <p role="status" className={message?.warning ? 'history-warning' : 'backup-message'}>{message?.text}</p>

      {history.otherHistory && mode === 'idle' && (
        <div className="backup-other">
          <p>{removing ? 'Your other history will be permanently deleted from this device.' : 'After a restore, your other history stays on this device, encrypted, until you delete it.'}</p>
          <div className="backup-actions">{removing ? <>
            <button type="button" className="subtle-button" disabled={busy} onClick={() => setRemoving(false)}>Cancel</button>
            <button type="button" className="subtle-button danger" disabled={busy} onClick={() => change('remove-other-history')}>Delete it</button>
          </> : <>
            <button type="button" className="subtle-button" disabled={busy} onClick={() => change('switch-history')}>Switch to it</button>
            <button type="button" className="subtle-button" disabled={busy} onClick={() => setRemoving(true)}>Delete it…</button>
          </>}</div>
        </div>
      )}
    </section>
  );
}
