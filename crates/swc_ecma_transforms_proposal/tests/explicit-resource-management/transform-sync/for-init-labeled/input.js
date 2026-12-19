outer: inner: for (using x = a; x.ok; x.next()) {
  if (x.skip) continue outer;
  if (x.done) break inner;
  doSomethingWith(x);
}
