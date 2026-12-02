import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { parse } from "yaml";
import { join } from "node:path";
import { products, targets, minimumNodes } from "./targets.mjs";
import { repository, run } from "./common.mjs";

const workflow = parse(
    readFileSync(
        join(repository, ".github/workflows/publish-npm-package.yml"),
        "utf8"
    )
);
test("release tagging installs rustfmt for the pre-push hook", () => {
    const action = parse(
        readFileSync(
            join(repository, ".github/actions/tag-git-release/action.yml"),
            "utf8"
        )
    );
    const steps = action.runs.steps;
    const setupIndex = steps.findIndex((step) =>
        step.uses?.startsWith("dtolnay/rust-toolchain@")
    );
    const publishIndex = steps.findIndex((step) =>
        step.run?.includes("./scripts/publish.sh")
    );
    assert(setupIndex >= 0 && setupIndex < publishIndex);
    assert.equal(
        steps[setupIndex].with.toolchain,
        readFileSync(join(repository, "rust-toolchain"), "utf8").trim()
    );
    assert.equal(steps[setupIndex].with.components, "rustfmt");
});

test("all products share a gate and publication cannot rebuild artifacts", () => {
    assert.deepEqual(workflow.jobs.build.strategy.matrix.package, products);
    assert.deepEqual(
        new Set(
            workflow.jobs.build.strategy.matrix.settings.map((s) => s.target)
        ),
        new Set(Object.keys(targets))
    );
    assert.deepEqual(workflow.jobs.publish.needs, ["verify-native-release", "publish-cli-assets"]);
    assert.deepEqual(workflow.jobs["publish-cli-assets"].needs, ["verify-native-release"]);
    const workerUpload = workflow.jobs.assemble.steps.find(
        (step) => step.name === "Preserve verified Darwin worker assets"
    );
    assert.equal(workerUpload.if, "matrix.package == 'core'");
    assert(workerUpload.with.name.startsWith("native-cli-workers-"));
    const workerDownload = workflow.jobs["publish-cli-assets"].steps.find(
        (step) => step.with?.name?.startsWith("native-cli-workers-")
    );
    assert.equal(workerDownload.with.name, workerUpload.with.name);
    assert.deepEqual(workflow.jobs.assemble.needs, ["build"]);
    assert(
        workflow.jobs["verify-native-release"].needs.includes(
            "test-carrier-platform"
        )
    );
    const preparation = workflow.jobs.assemble.steps.find(
        (s) => s.name === "Prepare and verify npm tarballs"
    );
    assert(
        preparation.run.includes("env -u GITHUB_REPOSITORY"),
        "GitHub writes must wait for the gate"
    );
    const publication = JSON.stringify(workflow.jobs.publish);
    assert(publication.includes("scripts/native/publish.mjs"));
    assert(
        !publication.includes("prepack") &&
            !publication.includes("pnpm publish")
    );
    const parent = parse(
        readFileSync(join(repository, ".github/workflows/publish.yml"), "utf8")
    );
    for (const kind of ["nightly", "stable"]) {
        assert.equal(parent.jobs["publish-npm-" + kind].strategy, undefined);
        assert.equal(
            parent.jobs["publish-npm-" + kind].with.package,
            undefined
        );
    }
});
test("both build environments finish packing before the independent upload check", () => {
    const steps = workflow.jobs.build.steps;
    for (const name of ["Build", "Build in docker"]) {
        const step = steps.find((s) => s.name === name);
        assert(step.run.includes("scripts/native/finalize.mjs"));
        assert(step.run.includes('bash -e -o pipefail -lc "$BUILD_SCRIPT"'));
    }
    assert(
        steps
            .find((s) => s.name === "Build in docker")
            .run.includes("-e SOURCE_COMMIT")
    );
    const check = steps.findIndex(
        (s) => s.name === "Verify final upload bytes"
    );
    assert(check > steps.findIndex((s) => s.name === "Build"));
    assert(check < steps.findIndex((s) => s.name === "Upload artifact"));
    assert.equal(steps.find((s) => s.name === "Upload artifact").if, undefined);
});
test("selected targets have Node 20 and 22 product, tarball and timing paths", () => {
    const covered = new Set();
    for (const name of [
        "test-macOS-windows-binding",
        "test-linux-x64-gnu-binding",
        "test-linux-x64-musl-binding",
    ]) {
        const job = workflow.jobs[name];
        assert.deepEqual(job.strategy.matrix.package, products);
        assert.deepEqual(job.strategy.matrix.node, ["20", "22"]);
        assert.deepEqual(job.needs, ["assemble"]);
        assert(JSON.stringify(job).includes("scripts/native/runtime.mjs"));
        for (const setting of job.strategy.matrix.settings)
            covered.add(setting.target);
    }
    assert.deepEqual(
        covered,
        new Set(
            Object.keys(targets).filter((target) => targets[target].carrier)
        )
    );
    assert.deepEqual(
        workflow.jobs["test-minimum-binding"].strategy.matrix.settings,
        products.flatMap((product) =>
            minimumNodes[product].map((node) => ({ package: product, node }))
        )
    );
});
test("embedded bash build scripts remain syntactically valid", () => {
    for (const setting of workflow.jobs.build.strategy.matrix.settings) {
        run("bash", ["-n"], { input: setting.build });
    }
});

test("s390x builds pass Rust's z10 baseline to every native compilation", () => {
    const setting = workflow.jobs.build.strategy.matrix.settings.find(
        (setting) => setting.target === "s390x-unknown-linux-gnu"
    );
    for (const product of products) {
        const output = run(
            "bash",
            [
                "-e",
                "-c",
                `
            pnpm() {
                printf '%s\\n' "$CFLAGS_s390x_unknown_linux_gnu"
            }
            chmod() { :; }
            ${setting.build}
        `,
            ],
            {
                env: {
                    ...process.env,
                    PACKAGE: product,
                    CFLAGS_s390x_unknown_linux_gnu: "",
                },
            }
        );
        assert.deepEqual(
            output.split("\n"),
            Array(product === "core" ? 2 : 1).fill("-march=z10")
        );
    }
});

test("native builds do not depend on the separate WASM installer", () => {
    for (const step of workflow.jobs.build.steps) {
        const commands = (step.run || "")
            .split("\n")
            .filter((line) => !line.trimStart().startsWith("#"))
            .join("\n");
        assert(!commands.includes("wasm-pack"));
    }
    for (const setting of workflow.jobs.build.strategy.matrix.settings)
        assert(!setting.build.includes("wasm-pack"));
    assert(
        workflow.jobs["publish-wasm"].steps.some((step) =>
            step.run?.includes("wasm-pack/installer/init.sh")
        )
    );
});

test("Windows ia32 builds use an available Node runtime after x64 installation", () => {
    const steps = workflow.jobs.build.steps;
    const install = steps.findIndex(
        (step) => step.name === "Install dependencies"
    );
    const x64 = steps.findIndex((step) => step.name === "Setup node x64");
    const x86 = steps.findIndex((step) => step.name === "Setup node x86");
    assert(x64 >= 0 && x64 < install && install < x86);
    assert.equal(steps[x64].with.architecture, "x64");
    assert.equal(steps[x64].with["node-version"], 24);
    assert.equal(steps[x86].with.architecture, "x86");
    assert.equal(steps[x86].with["node-version"], 22);
    assert.equal(
        steps[x86].if,
        "matrix.settings.target == 'i686-pc-windows-msvc'"
    );
    assert(x86 < steps.findIndex((step) => step.name === "Build"));
});

test("direct setup-node calls never infer pnpm caching, including minimum runtimes", () => {
    for (const job of Object.values(workflow.jobs)) {
        for (const step of job.steps || []) {
            if (step.uses?.startsWith("actions/setup-node@"))
                assert.equal(step.with["package-manager-cache"], false);
        }
    }
    const minimum = workflow.jobs["test-minimum-binding"].steps;
    const oldNode = minimum.findIndex((step) =>
        step.uses?.startsWith("actions/setup-node@")
    );
    assert(
        oldNode >
            minimum.findIndex(
                (step) => step.name === "Build TypeScript with tooling Node"
            )
    );
    const smoke = minimum.find(
        (step) =>
            step.name === "Test minimum runtime through both package layouts"
    );
    assert(smoke.run.includes('"$TOOLING_NODE" scripts/native/runtime.mjs'));
    assert(smoke.run.includes("export SWC_RUNTIME_NODE="));
});

test("source verification requires an immutable commit and cannot tag or publish", () => {
    const check = workflow.jobs["check-if-build-required"].steps.find(
        (step) => step.name === "Validate verification source"
    );
    for (const [source, skip, allowed] of [
        ["", "false", true],
        ["a".repeat(40), "true", true],
        ["a".repeat(40), "false", false],
        ["main", "true", false],
    ]) {
        const execute = () =>
            run("bash", ["-e", "-c", check.run], {
                env: {
                    ...process.env,
                    SOURCE_REF: source,
                    SKIP_PUBLISHING: skip,
                },
            });
        if (allowed) execute();
        else assert.throws(execute);
    }
    for (const [name, job] of Object.entries(workflow.jobs)) {
        if (name === "check-if-build-required") continue;
        for (const step of job.steps || []) {
            if (step.uses?.startsWith("actions/checkout@"))
                assert.equal(
                    step.with.ref,
                    name === "test-carrier-platform"
                        ? "${{ inputs.onlyCarrierTests && github.sha || inputs.sourceRef || format('v{0}', inputs.version) }}"
                        : "${{ inputs.sourceRef || format('v{0}', inputs.version) }}"
                );
        }
    }
    const parent = parse(
        readFileSync(join(repository, ".github/workflows/publish.yml"), "utf8")
    );
    const verify = parent.jobs["verify-native-source"];
    assert.equal(verify.with.skipPublishing, true);
    assert.equal(verify.with.publishWasm, false);
    assert.equal(verify.with.skipBuild, false);
    assert.equal(verify.with.sourceRef, "${{ inputs.verifySourceRef }}");
    assert.equal(verify.environment, undefined);
    assert.deepEqual(verify.permissions, {
        contents: "write",
        "id-token": "write",
    });
    assert(
        parent.jobs["determine-nightly-version"].if.includes(
            "inputs.verifySourceRef == ''"
        )
    );
    assert(workflow.jobs.publish.if.includes("!inputs.skipPublishing"));
    assert(workflow.jobs["publish-wasm"].if.includes("!inputs.skipPublishing"));
});
