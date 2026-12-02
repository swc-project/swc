import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const scripts = dirname(fileURLToPath(import.meta.url));
const root = mkdtempSync(join(tmpdir(), 'swc-cli-release-test-'));

function run(script, cwd, env = {}) {
  return spawnSync('sh', [script], {
    cwd,
    env: { ...process.env, ...env },
    encoding: 'utf8',
  });
}

try {
  const core = join(root, 'packages/core');
  const mac = join(core, 'artifacts/bindings-core-test-aarch64-apple-darwin');
  const intel = join(core, 'artifacts/bindings-core-test-x86_64-apple-darwin');
  mkdirSync(mac, { recursive: true });
  mkdirSync(intel, { recursive: true });
  for (const [dir, abi] of [[mac, 'darwin-arm64'], [intel, 'darwin-x64']]) {
    writeFileSync(join(dir, `swc.${abi}.node`), 'binding');
    writeFileSync(join(dir, 'swc'), abi);
  }

  const packageScript = join(scripts, '../packages/core/scripts/cli_artifacts.sh');
  let result = run(packageScript, core);
  assert.notEqual(result.status, 0, 'missing worker must fail packaging');

  // Restore the consumed CLI files before retrying the artifact move.
  for (const [dir, abi] of [[mac, 'darwin-arm64'], [intel, 'darwin-x64']]) {
    writeFileSync(join(dir, 'swc'), abi);
    writeFileSync(join(dir, `swcx-worker-${abi}`), `wrong-${abi}`);
  }
  result = run(packageScript, core);
  assert.notEqual(result.status, 0, 'mismatched worker must fail packaging');

  writeFileSync(join(mac, 'swc'), 'darwin-arm64');
  writeFileSync(join(mac, 'swcx-worker-darwin-arm64'), 'darwin-arm64');
  writeFileSync(join(intel, 'swc'), 'darwin-x64');
  rmSync(join(intel, 'swcx-worker-darwin-x64'));
  result = run(packageScript, core);
  assert.notEqual(result.status, 0, 'missing x64 worker must fail packaging');

  for (const [dir, abi] of [[mac, 'darwin-arm64'], [intel, 'darwin-x64']]) {
    writeFileSync(join(dir, 'swc'), abi);
    writeFileSync(join(dir, `swcx-worker-${abi}`), abi);
  }
  result = run(packageScript, core);
  assert.equal(result.status, 0, result.stderr);

  const bin = join(root, 'bin');
  mkdirSync(bin);
  const log = join(root, 'uploads');
  const releaseAssets = join(root, 'release-assets');
  mkdirSync(releaseAssets);
  writeFileSync(join(bin, 'gh'), `#!/bin/sh
if [ "$1" = release ] && [ "$2" = view ]; then
  test -f "$RELEASE_ASSETS/.release" || exit 1
  if [ "$4" = '--json' ]; then
    for path in "$RELEASE_ASSETS"/*; do
      test -f "$path" || continue
      name=$(basename "$path")
      if [ "$MISSING_ASSET" = '1' ] && [ "$name" = 'swcx-worker-darwin-x64' ]; then continue; fi
      printf '%s\\n' "$name"
    done
  fi
elif [ "$1" = release ] && [ "$2" = create ]; then
  touch "$RELEASE_ASSETS/.release"
  printf '%s\\n' "$*" >> "$UPLOAD_LOG"
elif [ "$1" = release ] && [ "$2" = download ]; then
  cp "$RELEASE_ASSETS/$5" "$7/$5"
  if [ "$CORRUPT_DOWNLOAD" = '1' ]; then printf 'corrupt' > "$7/$5"; fi
elif [ "$1" = release ] && [ "$2" = upload ]; then
  name=$(basename "$4")
  printf 'release upload %s\\n' "$name" >> "$UPLOAD_LOG"
  test ! -e "$RELEASE_ASSETS/$name" || exit 1
  if [ "$FAIL_UPLOAD_ONCE" = "$name" ] && [ ! -f "$RELEASE_ASSETS/.failed-$name" ]; then
    touch "$RELEASE_ASSETS/.failed-$name"
    exit 1
  fi
  cp "$4" "$RELEASE_ASSETS/$name"
else
  exit 1
fi
`, { mode: 0o755 });
  const upload = join(scripts, 'cli_upload_gh_release.sh');
  const env = { PATH: `${bin}:${process.env.PATH}`, UPLOAD_LOG: log, RELEASE_ASSETS: releaseAssets, RELEASE_VERSION: 'vtest' };
  const uploadAttempts = () => readFileSync(log, 'utf8').split('\n').filter((line) => line.startsWith('release upload '));

  result = run(upload, root, { ...env, FAIL_UPLOAD_ONCE: 'swcx-worker-darwin-x64' });
  assert.notEqual(result.status, 0, 'partial upload must fail before publication');
  assert.equal(uploadAttempts().length, 4);
  assert.equal(existsSync(join(releaseAssets, 'swcx-worker-darwin-x64')), false);

  writeFileSync(join(releaseAssets, 'swc-darwin-x64'), 'wrong');
  result = run(upload, root, env);
  assert.notEqual(result.status, 0, 'a mismatch must block uploads of missing assets');
  assert.match(result.stderr, /Release asset differs from local build: swc-darwin-x64/);
  assert.equal(uploadAttempts().length, 4);
  writeFileSync(join(releaseAssets, 'swc-darwin-x64'), 'darwin-x64');

  result = run(upload, root, env);
  assert.equal(result.status, 0, result.stderr);
  const uploads = readFileSync(log, 'utf8');
  assert.match(uploads, /release create vtest --verify-tag --title vtest/);
  assert.match(uploads, /swcx-worker-darwin-arm64/);
  assert.match(uploads, /swcx-worker-darwin-x64/);
  assert.doesNotMatch(uploads, /--clobber/);
  assert.equal(uploadAttempts().length, 5, 'retry should upload only the missing asset');

  result = run(upload, root, env);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(readFileSync(log, 'utf8'), uploads, 'identical assets must not be reuploaded');

  result = run(upload, root, { ...env, CORRUPT_DOWNLOAD: '1' });
  assert.notEqual(result.status, 0, 'downloaded worker must match the staged binary');

  result = run(upload, root, { ...env, MISSING_ASSET: '1' });
  assert.notEqual(result.status, 0, 'both Darwin worker assets must be present on the release');
  assert.equal(uploadAttempts().length, 6, 'a hidden asset must not be silently accepted');

  writeFileSync(join(releaseAssets, 'swc-darwin-x64'), 'wrong');
  result = run(upload, root, env);
  assert.notEqual(result.status, 0, 'mismatched existing CLI asset must block publication');
  assert.match(result.stderr, /Release asset differs from local build: swc-darwin-x64/);
  assert.equal(uploadAttempts().length, 6, 'mismatch must not replace an asset');
  writeFileSync(join(releaseAssets, 'swc-darwin-x64'), 'darwin-x64');

  writeFileSync(join(releaseAssets, 'swcx-worker-darwin-x64'), 'wrong');
  result = run(upload, root, env);
  assert.notEqual(result.status, 0, 'mismatched existing worker must block publication');
  assert.match(result.stderr, /Release asset differs from local build: swcx-worker-darwin-x64/);
  assert.equal(uploadAttempts().length, 6);
  writeFileSync(join(releaseAssets, 'swcx-worker-darwin-x64'), 'darwin-x64');

  writeFileSync(join(core, 'artifacts_cli/swcx-worker-darwin-arm64'), 'mismatch');
  result = run(upload, root, env);
  assert.notEqual(result.status, 0, 'mismatched asset must fail before upload');
  assert.equal(uploadAttempts().length, 6);
  console.log('SWC CLI artifact packaging and upload gates verified');
} finally {
  rmSync(root, { recursive: true, force: true });
}
