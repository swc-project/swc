async function f() {
  for (await using x = a, y = b; x.ok; x.next()) {
    doSomethingWith(x, y);
  }
}
