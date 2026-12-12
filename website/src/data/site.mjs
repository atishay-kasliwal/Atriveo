export const site = {
  name: 'Atriveo',
  url: 'https://atriveo.com',
  description: 'A free, open-source clipboard workspace for macOS and Windows. Designed to work offline. Built with the community, in the open.',
  repository: 'https://github.com/atishay-kasliwal/Atriveo',
  status: 'In early development',
  measurementId: 'G-RX5HTCRR3X',
};

export const links = {
  github: site.repository,
  issues: `${site.repository}/issues`,
  bug: `${site.repository}/issues/new?template=bug_report.yml`,
  feature: `${site.repository}/issues/new?template=feature_request.yml`,
  planned: `${site.repository}/issues/new?template=planned_work.yml`,
  pulls: `${site.repository}/pulls`,
  contributing: `${site.repository}/blob/main/CONTRIBUTING.md`,
  milestones: `${site.repository}/milestones`,
  roadmap: 'https://github.com/users/atishay-kasliwal/projects/1',
  security: `${site.repository}/security/advisories/new`,
  onboarding: `${site.repository}/issues/99`,
  license: `${site.repository}/blob/main/LICENSE`,
};

export const stages = [
  { label: 'Research and design', state: 'Direction approved', detail: 'Product requirements, the horizontal workspace and the Pearl/Smoked visual direction are documented.' },
  { label: 'Desktop foundation', state: 'Current work', detail: 'The macOS and Windows foundation is being built and tested with synthetic content.' },
  { label: 'Capture, storage and workspace', state: 'Next', detail: 'Reliable capture, privacy controls, local search and seven content categories come before advanced integrations.' },
  { label: 'Public beta and first release', state: 'Later', detail: 'Both platforms need installation, accessibility, security and performance validation before release.' },
];

export const commands = [
  { id: 'browse-issues', label: 'Find an issue', command: 'gh issue list --repo atishay-kasliwal/Atriveo', detail: 'Search existing work before opening something new.' },
  { id: 'clone-repository', label: 'Get the source', command: 'gh repo clone atishay-kasliwal/Atriveo', detail: 'Read the contribution guide and the issue scope first.' },
  { id: 'community-check', label: 'Check a PR description', command: 'node tools/community/cli.mjs pr-check --file docs/website/example-pr.md --branch docs/117-example', detail: 'The CLI checks the issue link, review sections and verification record.' },
];
