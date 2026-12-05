const swc = require("../../");
const path = require("path");
const vm = require("node:vm");

// it("should handle browserslistrc", () => {
//   const filename = path.resolve(
//     __dirname + "/../tests/env/default/input.js"
//   );
//   expect(swc.transformFileSync(filename).code.trim()).toContain(
//     `const a of foo`
//   );
// });

it("should handle targets in env", () => {
    const filename = path.resolve(
        __dirname + "/../../tests/env/targets/input.js",
    );
    expect(swc.transformFileSync(filename).code.trim()).toContain(
        `const a of foo`,
    );
});

/**
 * Whether the current runtime can parse regexp modifiers such as `(?m:...)`.
 *
 * Node.js 20 and 22 (V8 < 12.5) reject them with a `SyntaxError`, but the
 * bindings are tested on those versions too.
 */
const supportsRegExpModifiers = (() => {
    try {
        new RegExp("(?m:a)");
        return true;
    } catch {
        return false;
    }
})();

it("preserves scoped regexp modifiers for Safari and iOS 26", () => {
    const filename = path.resolve(
        __dirname,
        "../../tests/env/regexp-modifiers/input.js",
    );
    const { code } = swc.transformFileSync(filename, {
        swcrc: false,
        configFile: false,
        env: { targets: { safari: "26", ios: "26" } },
    });
    expect(code).toContain("/(?m:^a)/");
    // Safari and iOS 26 support regexp modifiers, so the output keeps them.
    // Run the output only when this Node.js version can parse it.
    if (supportsRegExpModifiers) {
        expect(vm.runInNewContext(code)).toBe(true);
    }
});
