f("" && x);
if (x || "") g();
if ("" && x) g();
if (x ?? "") g();
if (!42) g();
f(!x || !"abc");
f(!x && !"");
f(x ? !"abc" : !"");
f(x ? true : false);
