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
      if (fullStudy) fullStudy.href = `/images/${theme === "dark" ? "smoked" : "pearl"}-study.svg`;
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

  for (const explorer of document.querySelectorAll('[data-category-explorer]')) {
    const tabs = [...explorer.querySelectorAll('[data-category-tab]')];
    const panels = [...explorer.querySelectorAll('[data-category-panel]')];
    function selectCategory(tab, moveFocus = false) {
      const selected = tab.dataset.categoryTab;
      for (const candidate of tabs) {
        const active = candidate === tab;
        candidate.setAttribute('aria-selected', String(active));
        candidate.tabIndex = active ? 0 : -1;
      }
      for (const panel of panels) {
        panel.hidden = panel.dataset.categoryPanel !== selected;
        if (!panel.hidden && !window.matchMedia('(prefers-reduced-motion: reduce)').matches) panel.animate([{ opacity: 0.6, translate: '0 4px' }, { opacity: 1, translate: '0 0' }], { duration: 180, easing: 'ease-out' });
      }
      if (moveFocus) { tab.focus(); tab.scrollIntoView({ block: 'nearest', inline: 'nearest' }); }
    }
    for (const [index, tab] of tabs.entries()) {
      tab.addEventListener('click', () => selectCategory(tab));
      tab.addEventListener('keydown', (event) => {
        let next;
        if (event.key === 'ArrowRight') next = (index + 1) % tabs.length;
        if (event.key === 'ArrowLeft') next = (index - 1 + tabs.length) % tabs.length;
        if (event.key === 'Home') next = 0;
        if (event.key === 'End') next = tabs.length - 1;
        if (next === undefined) return;
        event.preventDefault();
        selectCategory(tabs[next], true);
      });
    }
  }

  const menu = document.querySelector('.mobile-nav');
  document.addEventListener('keydown', (event) => { if (event.key === 'Escape' && menu?.open) { menu.open = false; menu.querySelector('summary')?.focus(); } });
}
