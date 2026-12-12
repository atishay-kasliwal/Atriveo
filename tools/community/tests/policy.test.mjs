import test from 'node:test';
import assert from 'node:assert/strict';
import { checkCommitIdentity, checkDeploymentInput, checkPullRequest, linkedIssues, pullRequestTemplate } from '../policy.mjs';
import { runCli } from '../cli.mjs';

const body = `## Linked issue\nRefs #117. Related work is tracked in #118.\n\n## Problem and resulting behavior\nA small website change makes the contribution path clearer.\n\n## Approval gates\nThe owner authorized this isolated website and community work.\n\n## Verification\nPASS: local unit and static checks. Browser checks not run in this fixture.\n\n## Flowchart and documentation\nThe website flowchart was reviewed; this example changes no data boundary.\n\n## Impact and recovery\nNo app content is touched. Revert the site-only commit if necessary.\n\n## Review and merge record\nReady for review; no owner merge authorization is claimed.\n`;

test('a concrete issue-linked PR passes the policy check', () => {
  assert.equal(checkPullRequest({ body, branch: 'feat/117-community-website' }).ok, true);
});

test('commented or fenced issue examples cannot satisfy the issue link', () => {
  for (const text of ['<!-- Refs #117 -->', '```md\nRefs #117\n```', '~~~\nRefs #117\n~~~']) assert.deepEqual(linkedIssues(text), []);
});

test('branch and linked issue numbers must agree', () => {
  assert.equal(checkPullRequest({ body, branch: 'feat/118-unlinked-change' }).ok, false);
  assert.equal(checkPullRequest({ body, branch: 'main' }).ok, false);
  assert.equal(checkPullRequest({ body, branch: 'feat/0-invalid' }).ok, false);
});

test('empty verification and review placeholders cannot masquerade as evidence', () => {
  const empty = body.replace('PASS: local unit and static checks. Browser checks not run in this fixture.', 'TODO');
  assert.equal(checkPullRequest({ body: empty, branch: 'feat/117-community-website' }).ok, false);
  assert.equal(checkPullRequest({ body: body.replace('## Verification', '## Something else'), branch: 'feat/117-community-website' }).ok, false);
});

test('attribution trailers are rejected without forcing outside contributors to impersonate the owner', () => {
  const human = { message: 'docs: improve setup (#117)', author: { name: 'Contributor', email: 'contributor@example.org' }, committer: { name: 'Contributor', email: 'contributor@example.org' } };
  assert.equal(checkCommitIdentity(human).ok, true);
  assert.equal(checkCommitIdentity(human, { ownerAuthored: true }).ok, false);
  assert.equal(checkCommitIdentity({ ...human, message: human.message + '\n\nCo-authored-by: Synthetic <example@example.org>' }).ok, false);
  const owner = { name: 'Atishay Kasliwal', email: 'katishay@gmail.com' };
  assert.equal(checkCommitIdentity({ message: human.message, author: owner, committer: owner }, { ownerAuthored: true }).ok, true);
});

test('manual protected deployment requires an immutable SHA and credentials', () => {
  const valid = { eventName: 'workflow_dispatch', ref: 'refs/heads/main', sha: 'a'.repeat(40), environmentProtected: true, secretsPresent: true };
  assert.equal(checkDeploymentInput(valid).ok, true);
  for (const mutation of [{ eventName: 'pull_request' }, { ref: 'refs/heads/feat/117-preview' }, { sha: 'main' }, { sha: 'a; echo bad' }, { environmentProtected: false }, { secretsPresent: false }]) assert.equal(checkDeploymentInput({ ...valid, ...mutation }).ok, false);
});

test('templates are helpful drafts, not falsely passing completed reviews', () => {
  assert.throws(() => pullRequestTemplate(-1), TypeError);
  assert.equal(checkPullRequest({ body: pullRequestTemplate(117), branch: 'docs/117-example' }).ok, false);
});

test('CLI help is local and unknown commands fail rather than executing anything', async () => {
  const output = [];
  assert.equal(await runCli(['help'], (line) => output.push(line)), 0);
  assert.match(output[0], /pr-check/);
  await assert.rejects(() => runCli(['exec', '--shell', 'synthetic']), /Unknown command/);
});
