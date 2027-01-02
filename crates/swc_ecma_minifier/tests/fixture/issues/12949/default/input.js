f("abc" ? 1 : 2);
f("abc" || x);
f(!"abc");
if (!"abc") g();
if (x || "abc") g();
while ("") g();
if ("abc") g(); else h();
