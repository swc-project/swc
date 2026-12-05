const log = [];

function resource(name) {
  return {
    [Symbol.dispose]() {
      log.push("dispose " + name);
    },
  };
}

function f() {
  for (using a = resource("a"); false; ) {
    log.push("unreachable");
  }
  log.push("after a");

  for (using b = resource("b"); ; ) break;
  log.push("after b");
}

f();
console.log(log.join(","));
