// Enforces the CONTRIBUTING.md rules that can be checked mechanically on a
// pull request: branch naming, a linked issue, and no assistant/tool
// attribution or co-author trailers in commits or the PR description.
// Runs in CI on pull_request events; reads GitHub's event payload.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const event = JSON.parse(readFileSync(process.env.GITHUB_EVENT_PATH, 'utf8'));
const pr = event.pull_request;
if (!pr) {
  console.log('PR policy: not a pull request event; nothing to check.');
  process.exit(0);
}

const problems = [];
const branch = pr.head.ref;
if (!/^(feat|fix|docs|test|refactor|perf|ci|chore)\/\d+-[a-z0-9][a-z0-9-]*$/.test(branch)) {
  problems.push(`Branch "${branch}" must be <type>/<issue-number>-<short-description>.`);
}

const body = pr.body ?? '';
if (!/\b(Refs|Closes|Fixes|Resolves)\s+#\d+/i.test(body)) {
  problems.push('PR description must link its tracking issue with "Refs #n" or "Closes #n".');
}

const ATTRIBUTION = [
  [/^co-authored-by:/im, 'a Co-authored-by trailer'],
  [/^(generated-by|assisted-by|ai-assisted):/im, 'a generated-by trailer'],
  [/generated (with|by) \[?(claude|codex|copilot|chatgpt|cursor|gemini)/i, 'a generated-with footer'],
  [/^[^\n]*(claude|codex|copilot|chatgpt|openai|anthropic)[^\n]*session:/im, 'a tool session link'],
  [/\u{1F916}/u, 'a robot attribution marker'],
];
const scan = (text, where) => {
  for (const [pattern, label] of ATTRIBUTION) if (pattern.test(text)) problems.push(`${where} contains ${label}.`);
};
scan(body, 'PR description');

const range = `${pr.base.sha}..${pr.head.sha}`;
const log = execFileSync('git', ['log', '--format=%H%x1f%an <%ae>%x1f%cn <%ce>%x1f%B%x1e', range], { encoding: 'utf8' });
const commits = log.split('\x1e').map((entry) => entry.trim()).filter(Boolean).map((entry) => entry.split('\x1f'));
for (const [sha, author, committer, message] of commits) {
  scan(message, `Commit ${sha.slice(0, 7)}`);
  console.log(`${sha.slice(0, 7)} author ${author} · committer ${committer}`);
}

if (problems.length) {
  for (const problem of problems) console.error(`✗ ${problem}`);
  process.exit(1);
}
console.log(`PR policy: branch, linked issue and ${commits.length} commit message(s) pass.`);
