#!/usr/bin/env node
import { readFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { checkPullRequest, pullRequestTemplate } from './policy.mjs';
import { checkSite } from './site-check.mjs';

function options(args) {
  const values = new Map();
  for (let index = 0; index < args.length; index++) {
    if (args[index] === '--json') values.set('json', true);
    else if (args[index].startsWith('--') && args[index + 1] && !args[index + 1].startsWith('--')) values.set(args[index].slice(2), args[++index]);
    else throw new Error('Unknown or incomplete CLI option.');
  }
  return values;
}

export async function runCli(args, output = console.log) {
  const [command = 'help', ...rest] = args;
  const flags = options(rest);
  if (command === 'help') {
    output('Atriveo community checks\n\n  pr-check --file <markdown> --branch <type/N-description> [--json]\n  pr-check --event <GitHub event JSON> [--json]\n  pr-template --issue <number>\n  site-check --dist <static output> [--json]\n\nChecks run locally and send no PR content to an external service.');
    return 0;
  }
  let result;
  if (command === 'pr-template') { output(pullRequestTemplate(Number(flags.get('issue')))); return 0; }
  if (command === 'pr-check') {
    let body, branch;
    if (flags.get('event')) {
      const event = JSON.parse(await readFile(flags.get('event'), 'utf8'));
      body = event.pull_request?.body ?? '';
      branch = event.pull_request?.head?.ref ?? '';
    } else {
      if (!flags.get('file') || !flags.get('branch')) throw new Error('PR check requires --file and --branch, or --event.');
      body = await readFile(flags.get('file'), 'utf8'); branch = flags.get('branch');
    }
    result = checkPullRequest({ body, branch });
  } else if (command === 'site-check') {
    if (!flags.get('dist')) throw new Error('Site check requires --dist.');
    result = await checkSite(flags.get('dist'));
  } else throw new Error('Unknown command. Run help for usage.');
  output(flags.get('json') ? JSON.stringify(result) : result.ok ? 'Checks passed.' : result.errors.map((message) => `- ${message}`).join('\n'));
  return result.ok ? 0 : 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  runCli(process.argv.slice(2)).then((code) => { process.exitCode = code; }).catch((error) => { console.error(error.message); process.exitCode = 2; });
}
