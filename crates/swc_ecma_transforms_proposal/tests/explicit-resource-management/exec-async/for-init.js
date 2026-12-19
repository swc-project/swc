return async function () {
  const log = [];

  function resource(name) {
    return {
      async [Symbol.asyncDispose || Symbol.for("Symbol.asyncDispose")]() {
        await null;
        log.push(`dispose ${name}`);
      }
    };
  }

  let i = 0;
  for (await using a = resource("a"), b = resource("b"); i < 2; i++) {
    log.push(`body ${i}`);
  }

  log.push("after");

  expect(log).toEqual(["body 0", "body 1", "dispose b", "dispose a", "after"]);

  for (await using x = null; false; );
}();
