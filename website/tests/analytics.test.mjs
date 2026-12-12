import test from 'node:test';
import assert from 'node:assert/strict';
import { JSDOM } from 'jsdom';
import { CONSENT_KEY, CONSENT_AGE, analyticsAvailable, canonicalPath, createAnalyticsController, eventForAction, parseConsent, sanitizedLocation } from '../src/scripts/analytics.mjs';

const instant = 1_800_000_000_000;
function environment({ url = 'https://atriveo.com/', preference, storageBlocked = false } = {}) {
  const dom = new JSDOM('<!doctype html><html><head><title>Atriveo</title></head><body></body></html>', { url });
  if (preference) dom.window.localStorage.setItem(CONSENT_KEY, JSON.stringify(preference));
  if (storageBlocked) Object.defineProperty(dom.window, 'localStorage', { get() { throw new Error('Storage unavailable'); } });
  let reloads = 0;
  const controller = createAnalyticsController({ window: dom.window, document: dom.window.document, measurementId: 'G-TEST123456', now: () => instant, reload: () => { reloads++; } });
  return { dom, window: dom.window, document: dom.window.document, controller, reloads: () => reloads };
}

test('first visit makes no analytics tag or data queue before a choice', () => {
  const { document, window, controller } = environment();
  assert.equal(controller.available, true);
  assert.equal(controller.preference(), null);
  assert.equal(document.querySelector('script'), null);
  assert.equal(window.dataLayer, undefined);
  assert.equal(controller.track('github_hero'), false);
});

test('declining never loads analytics and saves only a bounded preference', () => {
  const { document, window, controller } = environment();
  controller.choose('denied');
  assert.equal(document.querySelector('script'), null);
  assert.equal(document.cookie, '');
  assert.deepEqual(JSON.parse(window.localStorage.getItem(CONSENT_KEY)), { version: 1, analytics: 'denied', expiresAt: instant + CONSENT_AGE });
  assert.equal(controller.track('github_hero'), false);
});

test('opt-in loads once, denies advertising and sets sanitized explicit page configuration', () => {
  const { document, window, controller } = environment({ url: 'https://atriveo.com/contribute/?private=synthetic#details' });
  controller.choose('granted');
  controller.choose('granted');
  assert.equal(document.querySelectorAll('#atriveo-analytics-tag').length, 1);
  assert.equal(document.querySelector('script').referrerPolicy, 'no-referrer');
  const queue = window.dataLayer.map((item) => Array.from(item));
  const config = queue.find((item) => item[0] === 'config')[2];
  assert.equal(config.send_page_view, false);
  assert.equal(config.allow_google_signals, false);
  assert.equal(config.allow_ad_personalization_signals, false);
  assert.equal(config.page_location, 'https://atriveo.com/contribute/');
  assert.equal(config.page_referrer, '');
  for (const consent of queue.filter((item) => item[0] === 'consent')) {
    assert.equal(consent[2].ad_storage, 'denied');
    assert.equal(consent[2].ad_user_data, 'denied');
    assert.equal(consent[2].ad_personalization, 'denied');
  }
  assert.equal(JSON.stringify(queue).includes('synthetic'), false);
});

test('withdrawal disables collection, clears accessible GA cookies and reloads without a denied ping', () => {
  const { document, window, controller, reloads } = environment();
  controller.choose('granted');
  document.cookie = '_ga=synthetic; Path=/; Secure';
  document.cookie = '_ga_TEST123456=synthetic; Path=/; Secure';
  const queueLength = window.dataLayer.length;
  controller.choose('denied');
  assert.equal(window['ga-disable-G-TEST123456'], true);
  assert.equal(document.querySelector('script'), null);
  assert.equal(document.cookie, '');
  assert.equal(controller.track('github_hero'), false);
  assert.equal(window.dataLayer.length, queueLength);
  assert.equal(reloads(), 1);
});

test('expired, corrupt and excessive-duration consent do not load a tag', () => {
  for (const raw of ['broken', '{}', JSON.stringify({ version: 1, analytics: 'yes', expiresAt: instant + 1000 }), JSON.stringify({ version: 1, analytics: 'granted', expiresAt: instant - 1 }), JSON.stringify({ version: 1, analytics: 'granted', expiresAt: instant + CONSENT_AGE * 2 })]) assert.equal(parseConsent(raw, instant), null);
  const { controller, document } = environment({ preference: { version: 1, analytics: 'granted', expiresAt: instant - 1 } });
  assert.equal(controller.preference(), null);
  assert.equal(document.querySelector('script'), null);
});

test('a valid saved opt-in is restored without extending its expiration', () => {
  const saved = { version: 1, analytics: 'granted', expiresAt: instant + 5000 };
  const { controller, window } = environment({ preference: saved });
  assert.equal(controller.isLoaded(), true);
  assert.equal(JSON.parse(window.localStorage.getItem(CONSENT_KEY)).expiresAt, saved.expiresAt);
});

test('preview hosts and missing or malformed IDs cannot load analytics', () => {
  for (const hostname of ['localhost', '127.0.0.1', 'branch.atriveo-website.pages.dev', 'atishaykasliwal.com', 'atriveo.com.example.org']) assert.equal(analyticsAvailable('G-TEST123456', hostname), false);
  for (const id of ['', 'G-"bad', 'UA-12345', 'https://example.org', null]) assert.equal(analyticsAvailable(id, 'atriveo.com'), false);
  const { controller, document } = environment({ url: 'http://localhost:4322/' });
  controller.choose('granted');
  assert.equal(document.querySelector('script'), null);
});

test('unknown actions and unknown paths cannot leak free-form values', () => {
  assert.equal(eventForAction('synthetic private text', { pathname: '/' }), null);
  assert.equal(eventForAction('__proto__', { pathname: '/' }), null);
  assert.equal(canonicalPath('/private/synthetic-address'), '/404/');
  assert.equal(sanitizedLocation({ pathname: '/privacy/', search: '?synthetic=private', hash: '#secret', origin: 'https://example.org' }), 'https://atriveo.com/privacy/');
  const event = eventForAction('issue_bug', { pathname: '/unknown-sensitive-value', search: '?private=true' });
  assert.deepEqual(event.parameters, { issue_type: 'bug', page_location: 'https://atriveo.com/404/', page_referrer: '' });
});

test('blocked local storage stays usable and invalid preference input is rejected', () => {
  const { controller, document } = environment({ storageBlocked: true });
  assert.equal(controller.preference(), null);
  assert.equal(document.querySelector('script'), null);
  assert.throws(() => controller.choose('unexpected'), TypeError);
  controller.choose('granted');
  assert.equal(controller.isLoaded(), true);
});

test('allowlisted events are emitted only after explicit consent', () => {
  const { controller, window } = environment();
  assert.equal(controller.track('copy_browse_issues'), false);
  controller.choose('granted');
  assert.equal(controller.track('copy_browse_issues'), true);
  const last = Array.from(window.dataLayer.at(-1));
  assert.equal(last[1], 'copy_setup_command');
  assert.deepEqual(last[2], { command_id: 'browse_issues', page_location: 'https://atriveo.com/', page_referrer: '' });
});
