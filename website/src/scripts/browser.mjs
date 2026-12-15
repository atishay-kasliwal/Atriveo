import { createAnalyticsController } from './analytics.mjs';
import { commands } from '../data/site.mjs';

export function initializeWebsite() {
  const analytics = createAnalyticsController({ window, document, measurementId: document.body.dataset.gaId, productionHost: document.body.dataset.productionHost });
  const banner = document.getElementById('consent-banner');
  const dialog = document.getElementById('consent-dialog');
  const status = document.getElementById('site-status');
  const current = document.getElementById('consent-current');
  if (banner) banner.hidden = !analytics.available || analytics.preference() !== null;

  function updatePreference() {
    if (current) current.textContent = !analytics.available ? 'Analytics is disabled on previews and non-production hosts.' : analytics.preference() === 'granted' ? 'Your current choice: analytics allowed.' : 'Your current choice: analytics off.';
    dialog?.querySelectorAll('[data-consent="granted"]').forEach((button) => { button.disabled = !analytics.available; });
  }
  updatePreference();
  document.querySelectorAll('[data-open-consent]').forEach((button) => button.addEventListener('click', () => { updatePreference(); dialog?.showModal(); }));
  document.querySelector('[data-close-consent]')?.addEventListener('click', () => dialog?.close());
  document.querySelectorAll('[data-consent]').forEach((button) => button.addEventListener('click', () => {
    analytics.choose(button.dataset.consent);
    if (banner) banner.hidden = true;
    updatePreference();
    dialog?.close();
    if (status) status.textContent = 'Analytics preference saved.';
  }));
  document.querySelectorAll('[data-analytics]').forEach((link) => link.addEventListener('click', () => analytics.track(link.dataset.analytics)));

  document.querySelectorAll('[data-study-theme]').forEach((button) => button.addEventListener('click', () => {
    const theme = button.dataset.studyTheme;
    if (!['light', 'dark'].includes(theme)) return;
    const study = document.querySelector('[data-study]');
    if (study) {
      study.dataset.mode = theme;
      const fullStudy = study.querySelector(".study-full-link");
      if (fullStudy) fullStudy.href = (theme === "dark" ? study.dataset.darkImage : study.dataset.lightImage) ?? fullStudy.href;
    }
    document.querySelectorAll('[data-study-theme]').forEach((control) => control.setAttribute('aria-pressed', String(control.dataset.studyTheme === theme)));
    document.querySelectorAll('.study-image').forEach((image) => image.setAttribute('aria-hidden', String(!image.classList.contains(`study-${theme}`))));
    analytics.track(`theme_${theme}`);
  }));

  for (const button of document.querySelectorAll('[data-copy-command]')) {
    button.addEventListener('click', async () => {
      const entry = commands.find((command) => command.id === button.dataset.copyCommand);
      if (!entry) return;
      try {
        await navigator.clipboard.writeText(entry.command);
        if (status) status.textContent = 'Command copied.';
        button.textContent = 'Copied';
        analytics.track(`copy_${entry.id.replaceAll('-', '_')}`);
        window.setTimeout(() => { button.textContent = 'Copy'; }, 1800);
      } catch { if (status) status.textContent = 'Copy is unavailable. Select the command and copy it manually.'; }
    });
  }

  for (const collection of document.querySelectorAll('[data-sample-search]')) {
    const input = collection.querySelector('[data-sample-query]');
    const clear = collection.querySelector('[data-clear-samples]');
    const count = collection.querySelector('[data-sample-count]');
    const empty = collection.querySelector('[data-sample-empty]');
    const items = [...collection.querySelectorAll('[data-sample-item]')];
    if (!(input instanceof HTMLInputElement)) continue;
    input.disabled = false;
    function filterSamples() {
      const query = input.value.slice(0, 200).trim().toLocaleLowerCase();
      const words = query.split(/\s+/).filter(Boolean);
      let visible = 0;
      for (const item of items) {
        const match = words.every((word) => (item.dataset.searchTokens ?? '').includes(word));
        item.hidden = !match;
        if (match) visible++;
      }
      if (count) count.textContent = `${visible} sample ${visible === 1 ? 'item' : 'items'}`;
      if (empty) empty.hidden = visible !== 0;
      if (clear) clear.hidden = !query;
    }
    input.addEventListener('input', filterSamples);
    input.addEventListener('keydown', (event) => {
      if (event.key !== 'Escape') return;
      input.value = '';
      filterSamples();
    });
    clear?.addEventListener('click', () => { input.value = ''; filterSamples(); input.focus(); });
    collection.querySelectorAll('[data-sample-suggestion]').forEach((button) => button.addEventListener('click', () => {
      input.value = button.dataset.sampleSuggestion ?? '';
      filterSamples();
      input.focus();
    }));
  }

  const menu = document.querySelector('.mobile-nav');
  document.addEventListener('keydown', (event) => { if (event.key === 'Escape' && menu?.open) { menu.open = false; menu.querySelector('summary')?.focus(); } });
}
