async function f() {
  for (await using x = null; false; );
  for (await using a = getA(), b = getB(); ; ) {
    break;
  }
}
