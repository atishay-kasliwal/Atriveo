export const PR_SECTIONS = [
  'Linked issue', 'Problem and resulting behavior', 'Approval gates', 'Verification',
  'Flowchart and documentation', 'Impact and recovery', 'Review and merge record',
];

export function visibleMarkdown(body) {
  let fenced = false;
  return body.replace(/<!--[\s\S]*?-->/g, '').split('\n').filter((line) => {
    if (/^\s*(```|~~~)/.test(line)) { fenced = !fenced; return false; }
    return !fenced;
  }).join('\n');
}

export function linkedIssues(body) {
  const text = visibleMarkdown(body);
  return [...new Set([...text.matchAll(/\b(?:refs?|closes?|fix(?:es)?|resolves?)\s+#([1-9]\d*)\b/gi)].map((match) => Number(match[1])))];
}

export function checkPullRequest({ body, branch }) {
  const errors = [];
  if (typeof body !== 'string' || body.length > 100_000) return { ok: false, errors: ['PR body must be text of at most 100,000 characters.'] };
  const visible = visibleMarkdown(body);
  const issueNumbers = linkedIssues(body);
  if (issueNumbers.length === 0) errors.push('Link an existing issue with Refs #N or Closes #N outside comments/code examples.');
  const branchMatch = /^(feat|fix|docs|test|ci|chore|refactor|perf)\/([1-9]\d*)-[a-z0-9]+(?:-[a-z0-9]+)*$/.exec(branch ?? '');
  if (!branchMatch) errors.push('Use type/issue-number-short-description for the branch.');
  else if (!issueNumbers.includes(Number(branchMatch[2]))) errors.push('The branch issue number must be linked in the PR body.');
  const headings = [...visible.matchAll(/^##\s+(.+?)\s*$/gm)];
  for (const section of PR_SECTIONS) {
    const index = headings.findIndex((match) => match[1].toLowerCase() === section.toLowerCase());
    if (index < 0) { errors.push(`Add the ${section} section.`); continue; }
    const heading = headings[index];
    const next = headings[index + 1];
    const content = visible.slice(heading.index + heading[0].length, next?.index ?? visible.length).trim();
    if (content.length < (section === 'Linked issue' ? 4 : 12) || /^(todo|tbd|n\/a|none|pending)[.!\s]*$/i.test(content)) errors.push(`Give a concrete explanation in ${section}.`);
    if (section === 'Verification' && !/\b(pass(?:ed)?|fail(?:ed)?|not run|blocked|manual|verified|not applicable)\b/i.test(content)) errors.push('Verification must state actual outcomes or why checks were not run.');
  }
  if (/<issue-number>|#<|\bTODO\b|\bTBD\b/.test(visible)) errors.push('Replace template placeholders before review.');
  if (/^\s*(?:co-authored-by:|generated[- ]by:)/im.test(body)) errors.push('Remove attribution/co-author trailers from the authored PR description.');
  return { ok: errors.length === 0, errors, issueNumbers };
}

export function checkCommitIdentity(commit, { ownerAuthored = false } = {}) {
  const errors = [];
  if (!commit || typeof commit.message !== 'string') return { ok: false, errors: ['Commit metadata is missing.'] };
  if (/^\s*(?:co-authored-by:|generated[- ]by:)/im.test(commit.message)) errors.push('Authored commits must not contain attribution/co-author trailers.');
  if (ownerAuthored) {
    for (const role of ['author', 'committer']) {
      if (commit[role]?.name !== 'Atishay Kasliwal' || commit[role]?.email !== 'katishay@gmail.com') errors.push(`Owner-authored branch commit ${role} must use the recorded owner name and Gmail.`);
    }
  }
  return { ok: errors.length === 0, errors };
}

export function checkDeploymentInput({ eventName, ref, sha, environmentProtected, secretsPresent }) {
  const errors = [];
  if (eventName !== 'workflow_dispatch') errors.push('Production deployment must be manually dispatched.');
  if (ref !== 'refs/heads/main') errors.push('Run the production workflow from main.');
  if (!/^[a-f0-9]{40}$/i.test(sha ?? '')) errors.push('Select an immutable 40-character commit SHA.');
  if (!environmentProtected) errors.push('Configure a required-reviewer website-production environment before deployment.');
  if (!secretsPresent) errors.push('Required Cloudflare deployment credentials are unavailable.');
  return { ok: errors.length === 0, errors };
}

export function pullRequestTemplate(issue) {
  if (!Number.isSafeInteger(issue) || issue <= 0) throw new TypeError('Issue number must be a positive integer.');
  return PR_SECTIONS.map((section) => `## ${section}\n\n${section === 'Linked issue' ? `Refs #${issue}.` : 'TODO: describe the concrete scope and evidence.'}`).join('\n\n') + '\n';
}
