export const CONSENT_KEY = 'atriveo:website-consent:v1';
export const CONSENT_AGE = 90 * 24 * 60 * 60 * 1000;
export const ROUTES = new Set(['/', '/contribute/', '/roadmap/', '/privacy/', '/security/', '/404/']);

const ACTIONS = Object.freeze({
  github_header: ['github_click', { placement: 'header' }],
  github_mobile: ['github_click', { placement: 'mobile_navigation' }],
  github_hero: ['github_click', { placement: 'hero' }],
  github_contribute: ['github_click', { placement: 'contribution_page' }],
  github_issues: ['github_click', { placement: 'issue_list' }],
  issue_bug: ['issue_template_click', { issue_type: 'bug' }],
  issue_feature: ['issue_template_click', { issue_type: 'feature' }],
  issue_planned: ['issue_template_click', { issue_type: 'planned_work' }],
  theme_light: ['design_preview_change', { appearance: 'light' }],
  theme_dark: ['design_preview_change', { appearance: 'dark' }],
  copy_browse_issues: ['copy_setup_command', { command_id: 'browse_issues' }],
  copy_clone_repository: ['copy_setup_command', { command_id: 'clone_repository' }],
  copy_community_check: ['copy_setup_command', { command_id: 'community_check' }],
});

export function canonicalPath(pathname) {
  const path = pathname.endsWith('/') ? pathname : `${pathname}/`;
  return ROUTES.has(path) ? path : '/404/';
}

export function sanitizedLocation(location) {
  return `https://atriveo.com${canonicalPath(location.pathname)}`;
}

export function parseConsent(raw, now = Date.now()) {
  if (!raw) return null;
  try {
    const value = JSON.parse(raw);
    if (value?.version !== 1 || !['granted', 'denied'].includes(value.analytics)) return null;
    if (!Number.isFinite(value.expiresAt) || value.expiresAt <= now || value.expiresAt > now + CONSENT_AGE + 1000) return null;
    return { version: 1, analytics: value.analytics, expiresAt: value.expiresAt };
  } catch { return null; }
}

export function analyticsAvailable(measurementId, hostname, productionHost = 'atriveo.com') {
  return typeof measurementId === 'string' && /^G-[A-Z0-9]{6,20}$/.test(measurementId) && hostname === productionHost;
}

export function eventForAction(action, location) {
  if (!Object.hasOwn(ACTIONS, action)) return null;
  const [name, parameters] = ACTIONS[action];
  return { name, parameters: { ...parameters, page_location: sanitizedLocation(location), page_referrer: '' } };
}

export function clearAnalyticsCookies(document, hostname) {
  const names = document.cookie.split(';').map((entry) => entry.trim().split('=')[0]).filter((name) => /^_ga(?:_|$)|^_gid$|^_gat(?:_|$)/.test(name));
  for (const name of names) {
    for (const domain of ['', hostname, `.${hostname}`]) {
      document.cookie = `${name}=; Max-Age=0; Path=/; SameSite=Lax${domain ? `; Domain=${domain}` : ''}`;
    }
  }
}

export function createAnalyticsController({ window, document, measurementId, productionHost = 'atriveo.com', now = () => Date.now(), reload = () => window.location.reload() }) {
  const available = analyticsAvailable(measurementId, window.location.hostname, productionHost);
  let consent = null;
  let loaded = false;
  try { consent = parseConsent(window.localStorage.getItem(CONSENT_KEY), now()); } catch { /* Storage may be unavailable; stay opt-in. */ }
  const disableKey = `ga-disable-${measurementId}`;
  window[disableKey] = true;

  function load() {
    if (!available || loaded || consent?.analytics !== 'granted') return;
    window[disableKey] = false;
    window.dataLayer = window.dataLayer ?? [];
    window.gtag = function () { window.dataLayer.push(arguments); };
    window.gtag('consent', 'default', { analytics_storage: 'denied', ad_storage: 'denied', ad_user_data: 'denied', ad_personalization: 'denied' });
    window.gtag('consent', 'update', { analytics_storage: 'granted', ad_storage: 'denied', ad_user_data: 'denied', ad_personalization: 'denied' });
    window.gtag('set', 'ads_data_redaction', true);
    window.gtag('set', 'url_passthrough', false);
    window.gtag('js', new Date(now()));
    window.gtag('config', measurementId, {
      send_page_view: false,
      allow_google_signals: false,
      allow_ad_personalization_signals: false,
      page_location: sanitizedLocation(window.location),
      page_referrer: '',
      cookie_domain: productionHost,
      cookie_expires: CONSENT_AGE / 1000,
      cookie_update: false,
      cookie_flags: 'SameSite=Lax;Secure',
    });
    const script = document.createElement('script');
    script.id = 'atriveo-analytics-tag';
    script.async = true;
    script.referrerPolicy = 'no-referrer';
    script.src = `https://www.googletagmanager.com/gtag/js?id=${encodeURIComponent(measurementId)}`;
    document.head.append(script);
    loaded = true;
    window.gtag('event', 'page_view', { page_location: sanitizedLocation(window.location), page_referrer: '', page_title: `Atriveo ${canonicalPath(window.location.pathname)}` });
  }

  function choose(value) {
    if (!['granted', 'denied'].includes(value)) throw new TypeError('Unknown consent preference.');
    const hadTag = loaded;
    consent = { version: 1, analytics: value, expiresAt: now() + CONSENT_AGE };
    try { window.localStorage.setItem(CONSENT_KEY, JSON.stringify(consent)); } catch { /* Choice still applies to this page. */ }
    if (value === 'granted') load();
    else {
      window[disableKey] = true;
      clearAnalyticsCookies(document, productionHost);
      document.getElementById('atriveo-analytics-tag')?.remove();
      loaded = false;
      // Basic mode: do not send a denied-consent ping. Reload without the tag.
      if (hadTag) reload();
    }
    return consent.analytics;
  }

  function track(action) {
    const event = eventForAction(action, window.location);
    if (!available || !loaded || consent?.analytics !== 'granted' || !event || window[disableKey]) return false;
    window.gtag('event', event.name, event.parameters);
    return true;
  }

  load();
  return { available, choose, track, preference: () => consent?.analytics ?? null, isLoaded: () => loaded };
}
