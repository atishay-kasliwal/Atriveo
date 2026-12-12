import { execFileSync } from 'node:child_process';
import { checkDeploymentInput } from './policy.mjs';

const repo = process.env.GITHUB_REPOSITORY;
if (repo !== 'atishay-kasliwal/Atriveo') throw new Error('Unexpected deployment repository.');
const raw = execFileSync('gh', ['api', `repos/${repo}/environments/website-production`], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
const environment = JSON.parse(raw);
const reviewerRule = environment.protection_rules?.find((rule) => rule.type === 'required_reviewers');
const result = checkDeploymentInput({
  eventName: process.env.GITHUB_EVENT_NAME,
  ref: process.env.GITHUB_REF,
  sha: process.env.SOURCE_SHA,
  environmentProtected: Boolean(reviewerRule?.reviewers?.length) && environment.can_admins_bypass === false,
  secretsPresent: Boolean(process.env.CLOUDFLARE_API_TOKEN && process.env.CLOUDFLARE_ACCOUNT_ID),
});
if (!result.ok) throw new Error(result.errors.join(' '));
execFileSync('git', ['merge-base', '--is-ancestor', process.env.SOURCE_SHA, 'origin/main'], { stdio: 'pipe' });
console.log('Production gate verified: manual main workflow, required reviewer, no admin bypass, immutable main-history source and available deployment credentials.');
