import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { GitHubClient } from "./github.mjs";
import {
  NO_NEW_CONTRIBUTORS_NOTE,
  NOTICE_MARKER,
  runPolicy,
  runScan,
} from "./run.mjs";

const source = await readFile(
  new URL("fixtures/contributors.yml", import.meta.url),
  "utf8"
);
const event = {
  pull_request: { number: 123, user: { login: "trustedperson", type: "User" } },
  sender: { login: "maintainer" },
};
const user = { login: "outside-user", type: "User" };
const open = { number: 123, state: "open", user };
const closed = { ...open, state: "closed" };

function fixture(responses) {
  const calls = [];
  const client = new GitHubClient({
    repository: "swc-project/swc",
    token: "test-token",
    fetchImpl: async (url, init) => {
      calls.push({ url, ...init });
      assert(responses.length, `Unexpected request: ${init.method} ${url}`);
      const { status = 200, body } = responses.shift();
      return new Response(JSON.stringify(body), { status });
    },
  });
  return { client, calls, responses };
}

function run(client, overrides = {}) {
  return runPolicy({
    eventName: "pull_request_target",
    event,
    source,
    client,
    closeUntrusted: true,
    ...overrides,
  });
}

test("closes a denied live author, not the event sender or stale payload author", async () => {
  const { client, calls, responses } = fixture([
    { body: open },
    { body: { permission: "read" } },
    { body: [] },
    { body: open },
    { body: { id: 1 } },
    { body: open },
    { body: closed },
  ]);
  const result = await run(client);
  assert.deepEqual(result, {
    allowed: false,
    reason: "unlisted",
    number: 123,
    author: "outside-user",
  });
  assert.equal(responses.length, 0);
  const comment = calls.find((call) => call.method === "POST");
  const commentBody = JSON.parse(comment.body).body;
  assert(commentBody.startsWith(NOTICE_MARKER));
  assert.equal(
    commentBody.split("\n\n").at(-1),
    "Please [open an issue](https://github.com/swc-project/swc/issues/new/choose) describing the bug or proposed improvement instead of submitting a pull request."
  );
  assert.equal(commentBody.split("\n\n").at(-2), NO_NEW_CONTRIBUTORS_NOTE);
  assert.doesNotMatch(
    commentBody,
    /contact an SWC maintainer|request inclusion|can be reopened|\.github\/contributors\.yml/
  );
  const close = calls.at(-1);
  assert.equal(close.method, "PATCH");
  assert.deepEqual(JSON.parse(close.body), { state: "closed" });
  assert(
    calls.every(
      (call) =>
        call.headers.Authorization === "Bearer test-token" &&
        !call.url.includes("test-token")
    )
  );
});

for (const action of ["opened", "reopened", "synchronize"]) {
  test(`does not duplicate the notice on ${action}`, async () => {
    const { client, calls } = fixture([
      { body: open },
      { body: { permission: "read" } },
      {
        body: [
          {
            user: { login: "github-actions[bot]", type: "Bot" },
            body: NOTICE_MARKER,
          },
        ],
      },
      { body: open },
      { body: open },
      { body: closed },
    ]);
    await run(client, { event: { ...event, action } });
    assert.equal(calls.filter((call) => call.method === "POST").length, 0);
    assert.equal(calls.filter((call) => call.method === "PATCH").length, 1);
  });
}

test("bots are allowed without a list entry or permission lookup", async () => {
  const { client, calls } = fixture([
    { body: { ...open, user: { login: "any-app[bot]", type: "Bot" } } },
  ]);
  assert.equal((await run(client)).allowed, true);
  assert.equal(calls.length, 1);
});

test("write access is sufficient without a list entry", async () => {
  const { client, calls } = fixture([
    { body: open },
    { body: { permission: "write", role_name: "custom-writer" } },
  ]);
  assert.equal((await run(client)).allowed, true);
  assert.equal(calls.length, 2);
});

test("a listed triager can contribute without write access", async () => {
  const { client, calls } = fixture([
    { body: { ...open, user: { login: "NextEngineer", type: "User" } } },
  ]);
  assert.equal((await run(client)).allowed, true);
  assert.equal(calls.length, 1);
});

test("a read-only CI check never comments or closes", async () => {
  const { client, calls } = fixture([
    { body: open },
    { body: { permission: "none" } },
  ]);
  assert.equal(
    (await run(client, { eventName: "pull_request", closeUntrusted: false }))
      .allowed,
    false
  );
  assert(calls.every((call) => call.method === "GET"));
});

test("refuses writes from pull_request", async () => {
  const { client, calls } = fixture([]);
  await assert.rejects(
    run(client, { eventName: "pull_request" }),
    /Only pull_request_target/
  );
  assert.equal(calls.length, 0);
});

for (const eventName of ["push", "merge_group", "workflow_dispatch"]) {
  test(`does not gate ${eventName}`, async () => {
    const { client, calls } = fixture([]);
    assert.deepEqual(await run(client, { eventName, event: {} }), {
      allowed: true,
      reason: "non-pull-request",
    });
    assert.equal(calls.length, 0);
  });
}

test("does not change an already closed or merged PR", async () => {
  const { client, calls } = fixture([{ body: { ...closed, merged: true } }]);
  await run(client);
  assert.equal(calls.length, 1);
});

test("rechecks state before posting a notice", async () => {
  const { client, calls } = fixture([
    { body: open },
    { body: { permission: "read" } },
    { body: [] },
    { body: closed },
  ]);
  await run(client);
  assert(calls.every((call) => call.method === "GET"));
});

test("rechecks state before closing, even after posting the notice", async () => {
  const { client, calls } = fixture([
    { body: open },
    { body: { permission: "read" } },
    { body: [] },
    { body: open },
    { body: { id: 1 } },
    { body: closed },
  ]);
  await run(client);
  assert.equal(calls.filter((call) => call.method === "PATCH").length, 0);
});

test("invalid YAML does not make API requests or close PRs", async () => {
  const { client, calls } = fixture([]);
  const invalid = await readFile(
    new URL("fixtures/invalid-contributors.yml", import.meta.url),
    "utf8"
  );
  await assert.rejects(
    run(client, { source: invalid }),
    /Invalid contributor YAML/
  );
  assert.equal(calls.length, 0);
});

for (const status of [403, 404, 429, 500]) {
  test(`permission API HTTP ${status} does not become a denial`, async () => {
    const { client, calls } = fixture([
      { body: open },
      { status, body: { message: "API failure" } },
    ]);
    await assert.rejects(run(client), new RegExp(`HTTP ${status}`));
    assert(calls.every((call) => call.method === "GET"));
  });
}

test("comment listing failures prevent automatic closure", async () => {
  const { client, calls } = fixture([
    { body: open },
    { body: { permission: "read" } },
    { status: 500, body: {} },
  ]);
  await assert.rejects(run(client), /HTTP 500/);
  assert(calls.every((call) => call.method === "GET"));
});

test("notices are paginated and user-written marker text is not trusted", async () => {
  const fake = {
    user: { login: "outside-user", type: "User" },
    body: NOTICE_MARKER,
  };
  const { client, calls } = fixture([
    { body: Array.from({ length: 100 }, () => fake) },
    {
      body: [
        {
          user: { login: "github-actions[bot]", type: "Bot" },
          body: NOTICE_MARKER,
        },
      ],
    },
  ]);
  assert.equal(await client.hasNotice(123, NOTICE_MARKER), true);
  assert(calls[1].url.endsWith("page=2"));
});

test("rejects missing PR numbers before requesting GitHub", async () => {
  const { client, calls } = fixture([]);
  await assert.rejects(run(client, { event: {} }), /pull request number/);
  assert.equal(calls.length, 0);
});

function scan(client, overrides = {}) {
  return runScan({ eventName: "schedule", source, client, ...overrides });
}

const pull = (number, login, type = "User") => ({
  number,
  state: "open",
  user: { login, type },
});

test("scan closes only unlisted authors and skips allowed ones without extra requests", async () => {
  const { client, calls, responses } = fixture([
    {
      body: [
        pull(1, "any-app[bot]", "Bot"),
        pull(2, "TrustedPerson"),
        pull(3, "outside-user"),
      ],
    },
    { body: { permission: "read" } },
    { body: open },
    { body: [] },
    { body: open },
    { body: { id: 1 } },
    { body: open },
    { body: closed },
  ]);
  assert.deepEqual(await scan(client), {
    checked: 3,
    denied: [{ number: 3, author: "outside-user" }],
    errors: [],
  });
  assert.equal(responses.length, 0);
  assert.match(calls[0].url, /\/pulls\?state=open&.*per_page=100&page=1$/);
  const writes = calls.filter((call) => call.method !== "GET");
  assert.deepEqual(
    writes.map((call) => `${call.method} ${new URL(call.url).pathname}`),
    [
      "POST /repos/swc-project/swc/issues/3/comments",
      "PATCH /repos/swc-project/swc/pulls/3",
    ]
  );
});

test("scan caches permission lookups per login", async () => {
  const { client, calls, responses } = fixture([
    { body: [pull(1, "Writer"), pull(2, "writer")] },
    { body: { permission: "admin" } },
  ]);
  assert.deepEqual(await scan(client), { checked: 2, denied: [], errors: [] });
  assert.equal(responses.length, 0);
  assert.equal(calls.length, 2);
});

test("scan paginates open pull requests", async () => {
  const bots = Array.from({ length: 100 }, (_, index) =>
    pull(index + 1, "any-app[bot]", "Bot")
  );
  const { client, calls } = fixture([{ body: bots }, { body: [] }]);
  assert.equal((await scan(client)).checked, 100);
  assert(calls[1].url.endsWith("page=2"));
});

test("scan continues after a failed PR and reports the failure", async () => {
  const { client, calls } = fixture([
    { body: [pull(1, "first-user"), pull(2, "second-user")] },
    { status: 500, body: {} },
    { body: { permission: "write" } },
  ]);
  const result = await scan(client);
  assert.deepEqual(result.denied, []);
  assert.deepEqual(result.errors, [
    { number: 1, error: result.errors[0].error },
  ]);
  assert.match(result.errors[0].error, /HTTP 500/);
  assert(calls.every((call) => call.method === "GET"));
});

test("scan does not close a PR whose live state is already closed", async () => {
  const { client, calls } = fixture([
    { body: [pull(3, "outside-user")] },
    { body: { permission: "read" } },
    { body: closed },
  ]);
  assert.deepEqual(await scan(client), { checked: 1, denied: [], errors: [] });
  assert(calls.every((call) => call.method === "GET"));
});

test("scan validates contributor YAML before requesting GitHub", async () => {
  const { client, calls } = fixture([]);
  const invalid = await readFile(
    new URL("fixtures/invalid-contributors.yml", import.meta.url),
    "utf8"
  );
  await assert.rejects(
    scan(client, { source: invalid }),
    /Invalid contributor YAML/
  );
  assert.equal(calls.length, 0);
});

for (const eventName of ["pull_request", "pull_request_target", "push"]) {
  test(`scan refuses ${eventName}`, async () => {
    const { client, calls } = fixture([]);
    await assert.rejects(
      scan(client, { eventName }),
      /may scan open pull requests/
    );
    assert.equal(calls.length, 0);
  });
}
