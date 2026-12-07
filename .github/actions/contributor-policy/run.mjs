import { checkContributor, parseContributors, Reason } from "./policy.mjs";

export const NOTICE_MARKER = "<!-- swc-contributor-policy -->";

/** Check the live PR author and optionally close a denied, still-open PR. */
export async function runPolicy({
  eventName,
  event,
  source,
  client,
  closeUntrusted = false,
}) {
  if (!["pull_request", "pull_request_target"].includes(eventName)) {
    return { allowed: true, reason: Reason.NON_PR };
  }
  if (closeUntrusted && eventName !== "pull_request_target") {
    throw new Error(
      "Only pull_request_target may close untrusted pull requests"
    );
  }
  const number = event.pull_request?.number;
  if (!Number.isSafeInteger(number) || number <= 0)
    throw new Error("A pull request number is required");

  // Validate the complete file before making any GitHub changes. A broken group
  // must not silently disappear and close otherwise trusted contributors' PRs.
  const contributors = parseContributors(source);
  return enforcePullRequest({
    number,
    contributors,
    client,
    closeUntrusted,
    getPermission: (login) => client.getPermission(login),
  });
}

/**
 * Event names that run the scheduled scan of all open pull requests.
 *
 * GitHub restricts `pull_request_target` on public repositories by default, so
 * the closing workflow cannot rely on per-PR events. A schedule runs only
 * default-branch code and never receives a contributor-controlled payload.
 */
export const SCAN_EVENTS = Object.freeze(["schedule", "workflow_dispatch"]);

/**
 * Check every open PR and close those whose live author is not allowed.
 *
 * The list response already contains each author, so allowed authors cost no
 * extra request, and permission lookups are cached per login. This keeps a
 * frequent schedule within the `GITHUB_TOKEN` rate limit. One failed PR does
 * not stop the scan; the failures are returned so the run fails visibly.
 */
export async function runScan({ eventName, source, client }) {
  if (!SCAN_EVENTS.includes(eventName)) {
    throw new Error(
      `Only ${SCAN_EVENTS.join(" or ")} may scan open pull requests`
    );
  }
  const contributors = parseContributors(source);
  const permissions = new Map();
  const getPermission = (login) => {
    const key = login.toLowerCase();
    if (!permissions.has(key))
      permissions.set(key, client.getPermission(login));
    return permissions.get(key);
  };

  let checked = 0;
  // Denied PRs were closed, or a maintainer closed them during the scan.
  const denied = [];
  const errors = [];
  for await (const pr of client.listOpenPullRequests()) {
    checked++;
    try {
      const decision = await checkContributor({
        author: pr.user,
        contributors,
        getPermission,
      });
      if (decision.allowed) continue;
      // Recheck the live PR before writing; the list may already be stale.
      const result = await enforcePullRequest({
        number: pr.number,
        contributors,
        client,
        closeUntrusted: true,
        getPermission,
      });
      if (!result.allowed && result.reason === Reason.UNLISTED)
        denied.push({ number: result.number, author: result.author });
    } catch (error) {
      errors.push({ number: pr?.number, error: error.message });
    }
  }
  return { checked, denied, errors };
}

/** Check the live PR author and optionally close a denied, still-open PR. */
async function enforcePullRequest({
  number,
  contributors,
  client,
  closeUntrusted,
  getPermission,
}) {
  if (!Number.isSafeInteger(number) || number <= 0)
    throw new Error("A pull request number is required");
  const pr = await client.getPullRequest(number);
  assertState(pr);
  if (pr.state === "closed")
    return { allowed: false, reason: Reason.CLOSED, number };
  const decision = await checkContributor({
    author: pr.user,
    contributors,
    getPermission,
  });
  const result = { ...decision, number, author: pr.user.login };
  if (decision.allowed || !closeUntrusted) return result;

  const hasNotice = await client.hasNotice(number, NOTICE_MARKER);
  const current = await client.getPullRequest(number);
  assertState(current);
  if (current.state === "closed") return result;
  if (!hasNotice) {
    await client.createComment(number, notice(client.repository));
  }
  // A maintainer can merge or close a PR while the notice is being posted.
  const beforeClose = await client.getPullRequest(number);
  assertState(beforeClose);
  if (beforeClose.state === "open") await client.closePullRequest(number);
  return result;
}

function assertState(pr) {
  if (!["open", "closed"].includes(pr?.state)) {
    throw new Error("GitHub returned an invalid pull request state");
  }
}

export const NO_NEW_CONTRIBUTORS_NOTE =
  "Thank you for your interest in contributing to SWC. This notice intentionally asks you to open an issue instead of contacting the maintainers. We do not add new accounts to the approved contributor list unless there are truly exceptional circumstances, so please do not leave comments or send messages that ask us to add your account. Also, our repository guidelines tell us not to use code from forks or fixes linked in comments, and reviewing such code takes a large amount of maintainer time. Because of this, links to forks or fixes do not help the project, so please do not post them in issues or pull requests. We appreciate your understanding.";

/** Build the comment posted before an unlisted author's PR is closed. */
function notice(repository) {
  return `${NOTICE_MARKER}\n\nThis repository accepts pull requests from approved contributors, users with write access, and bot accounts. Your account is not currently on the approved contributor list, so this pull request is being closed automatically.\n\n${NO_NEW_CONTRIBUTORS_NOTE}\n\nPlease [open an issue](https://github.com/${repository}/issues/new/choose) describing the bug or proposed improvement instead of submitting a pull request.`;
}
