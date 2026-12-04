const swc = require("../../");
const path = require("path");

// The bundler was removed. `bundle()` stays only for API compatibility and
// must reject with a clear error instead of crashing or doing nothing.
it("should reject because the bundler was removed", async () => {
    await expect(
        swc.bundle({
            name: "simple",
            entry: {
                simple: path.join(__dirname, "../../tests/spack/simple/a.js"),
            },
        }),
    ).rejects.toThrow("was removed from @swc/core");
});

it("should reject from the Compiler class too", async () => {
    const compiler = new swc.Compiler();
    await expect(compiler.bundle()).rejects.toThrow(
        "was removed from @swc/core",
    );
});
