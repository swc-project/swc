const log = [];

function resource(name) {
  return {
    name,
    [Symbol.dispose || Symbol.for("Symbol.dispose")]() {
      log.push(`dispose ${name}`);
    }
  };
}

const getters = [];
let i = 0;

outer: for (using a = resource("a"), b = resource("b"); i < 4; i++) {
  getters.push(() => a.name);
  log.push(`body ${i}`);
  if (i === 1) continue outer;
  if (i === 2) break outer;
}

log.push("after");

// The resources are disposed once, in reverse order, when the loop exits.
expect(log).toEqual([
  "body 0",
  "body 1",
  "body 2",
  "dispose b",
  "dispose a",
  "after"
]);
// `using` does not create a new binding for each iteration.
expect(getters.map((g) => g())).toEqual(["a", "a", "a"]);

let disposedBeforeThrow = false;
let caught;
try {
  for (using x = {
    [Symbol.dispose || Symbol.for("Symbol.dispose")]() {
      disposedBeforeThrow = true;
    }
  }; ; ) {
    throw new Error("body");
  }
} catch (e) {
  caught = e;
}

expect(caught.message).toBe("body");
expect(disposedBeforeThrow).toBe(true);

// A loop that does not run its body still disposes the resource.
let disposedNoIteration = false;
for (using x = {
  [Symbol.dispose || Symbol.for("Symbol.dispose")]() {
    disposedNoIteration = true;
  }
}; false; );
expect(disposedNoIteration).toBe(true);

// `null` and `undefined` are allowed.
for (using x = null, y = undefined; false; );
