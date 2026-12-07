import { appendFile, readFile } from "node:fs/promises";
import { GitHubClient } from "./github.mjs";
import { runPolicy, runScan, SCAN_EVENTS } from "./run.mjs";

try {
  const closeInput = process.env.POLICY_CLOSE_UNTRUSTED ?? "false";
  if (!["true", "false"].includes(closeInput)) {
    throw new Error("close-untrusted must be true or false");
  }
  const [event, source] = await Promise.all([
    readFile(process.env.GITHUB_EVENT_PATH, "utf8").then(JSON.parse),
    readFile(new URL("../../contributors.yml", import.meta.url), "utf8"),
  ]);
  const eventName = process.env.GITHUB_EVENT_NAME;
  const client = new GitHubClient({
    repository: process.env.GITHUB_REPOSITORY,
    token: process.env.POLICY_TOKEN,
    apiUrl: process.env.GITHUB_API_URL,
  });
  if (closeInput === "true" && SCAN_EVENTS.includes(eventName)) {
    // Scheduled enforcement: there is no single PR, so `allowed` is not set.
    const result = await runScan({ eventName, source, client });
    console.log(
      JSON.stringify({ operation: "contributor-policy-scan", ...result })
    );
    if (result.errors.length) process.exitCode = 1;
  } else {
    const result = await runPolicy({
      eventName,
      event,
      source,
      client,
      closeUntrusted: closeInput === "true",
    });
    console.log(JSON.stringify({ operation: "contributor-policy", ...result }));
    await appendFile(process.env.GITHUB_OUTPUT, `allowed=${result.allowed}\n`);
  }
} catch (error) {
  console.error(
    JSON.stringify({ operation: "contributor-policy", error: error.message })
  );
  process.exitCode = 1;
}
