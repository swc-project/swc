import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, realpathSync, rmSync, unlinkSync, writeFileSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const binary = process.argv[2];
assert.ok(binary, 'expected an absolute path to the swc binary');

function varint(value) {
  const bytes = [];
  do {
    const digit = value % 128;
    value = Math.floor(value / 128);
    bytes.push(value ? digit | 128 : digit);
  } while (value);
  return Buffer.from(bytes);
}

function field(tag, bytes) {
  return Buffer.concat([varint(tag), varint(bytes.length), bytes]);
}

function request(id, args, cancelled = false) {
  const body = Buffer.concat([
    ...args.map((arg) => field(10, Buffer.from(arg))),
    Buffer.from([24]), varint(id),
    ...(cancelled ? [Buffer.from([32, 1])] : []),
  ]);
  return Buffer.concat([varint(body.length), body]);
}

function readVarint(bytes, cursor) {
  let value = 0;
  let multiplier = 1;
  while (true) {
    assert.ok(cursor.offset < bytes.length, 'truncated varint');
    const digit = bytes[cursor.offset++];
    value += (digit & 127) * multiplier;
    if (!(digit & 128)) return value;
    multiplier *= 128;
  }
}

function responses(bytes) {
  const cursor = { offset: 0 };
  const result = [];
  while (cursor.offset < bytes.length) {
    const size = readVarint(bytes, cursor);
    const end = cursor.offset + size;
    assert.ok(end <= bytes.length, 'truncated response');
    const fields = new Map();
    while (cursor.offset < end) {
      const tag = readVarint(bytes, cursor);
      const number = Math.floor(tag / 8);
      const wire = tag % 8;
      if (wire === 0) {
        fields.set(number, readVarint(bytes, cursor));
      } else if (wire === 2) {
        const size = readVarint(bytes, cursor);
        fields.set(number, bytes.subarray(cursor.offset, cursor.offset + size));
        cursor.offset += size;
      } else {
        assert.fail(`unexpected response wire type ${wire}`);
      }
    }
    assert.equal(cursor.offset, end);
    result.push(fields);
  }
  return result;
}

function run(args, cwd, requests) {
  const child = spawnSync(binary, args, {
    cwd,
    input: Buffer.concat(requests),
    maxBuffer: 4 * 1024 * 1024,
  });
  assert.ifError(child.error);
  assert.equal(child.status, 0, child.stderr.toString());
  const result = responses(child.stdout);
  assert.equal(result.length, requests.length, child.stderr.toString());
  return result;
}

const scratch = mkdtempSync(join(tmpdir(), 'swc-cli-worker-'));
try {
  const root = realpathSync(scratch);
  const cwd = join(root, 'execroot/_main');
  const inputs = join(root, 'inputs');
  const out = join(root, 'out');
  mkdirSync(cwd, { recursive: true });
  mkdirSync(join(inputs, 'srcs'), { recursive: true });
  mkdirSync(out);
  writeFileSync(join(inputs, 'config.json'), '{"jsc":{"parser":{"syntax":"typescript"}}}');
  writeFileSync(join(inputs, 'srcs/main.ts'), 'export const answer: number = 42;');

  const ordinary = run(['--persistent_worker'], cwd, [
    request(7, ['compile', '--config-file', join(inputs, 'config.json'), '--source-maps=false', '--out-file', join(out, 'normal.js'), join(inputs, 'srcs/main.ts')]),
    request(8, ['compile', '--config-file', join(inputs, 'config.json'), '--source-maps=false', '--out-file', join(out, 'second.js'), join(inputs, 'srcs/main.ts')]),
    request(12, [], true),
  ]);
  for (const [index, response] of ordinary.slice(0, 2).entries()) {
    assert.equal(response.get(1), 0, response.get(2)?.toString());
    assert.equal(response.get(3), index + 7);
    assert.equal(response.has(5), false);
  }
  assert.equal(ordinary[2].get(1), 0);
  assert.equal(ordinary[2].get(3), 12);
  assert.equal(ordinary[2].get(4), 1);
  assert.equal(ordinary[2].has(5), false);
  assert.match(readFileSync(join(out, 'normal.js'), 'utf8'), /answer = 42/);
  assert.match(readFileSync(join(out, 'second.js'), 'utf8'), /answer = 42/);
  unlinkSync(join(out, 'normal.js'));
  unlinkSync(join(out, 'second.js'));

  const inlineArgs = ['compile', '--config-file=config.json', '--source-maps=false', '--out-file=result.js', 'srcs/main.ts'];
  const inline = run(['--clone-private-inline', '--persistent_worker'], cwd, [
    request(9, inlineArgs),
    request(10, inlineArgs),
    request(13, [], true),
  ]);
  for (const [index, response] of inline.slice(0, 2).entries()) {
    assert.equal(response.get(1), 0, response.get(2)?.toString());
    assert.equal(response.get(3), index + 9);
    assert.match(response.get(5).toString(), /answer = 42/);
    assert.equal(response.has(6), false);
  }
  assert.equal(inline[2].get(1), 0);
  assert.equal(inline[2].get(3), 13);
  assert.equal(inline[2].get(4), 1);
  assert.equal(inline[2].has(5), false);
  assert.equal(existsSync(join(out, 'inline.js')), false);

  const [mapped] = run(['--clone-private-inline', '--persistent_worker'], cwd, [
    request(14, [
      'compile', '--config-file=config.json', '--source-maps=true',
      '--source-file-name=../../srcs/main.ts', '--out-file=result.js', 'srcs/main.ts',
    ]),
  ]);
  assert.equal(mapped.get(1), 0, mapped.get(2)?.toString());
  assert.equal(mapped.get(3), 14);
  assert.match(mapped.get(5).toString(), /sourceMappingURL=result.js.map/);
  assert.deepEqual(JSON.parse(mapped.get(7).toString()).sources, ['../../srcs/main.ts']);
  assert.equal(existsSync(join(out, 'result.js')), false);
  assert.equal(existsSync(join(out, 'result.js.map')), false);

  writeFileSync(join(inputs, 'config.json'), '{"jsc":{"baseUrl":"."}}');
  const [fallback] = run(['--clone-private-inline', '--persistent_worker'], cwd, [request(11, inlineArgs)]);
  assert.equal(fallback.get(1), 125);
  assert.equal(fallback.get(3), 11);
  assert.equal(fallback.has(5), false);
  assert.equal(fallback.get(6), 1);
  console.log('SWC CLI worker framed compile, inline source map, and fallback verified');
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
