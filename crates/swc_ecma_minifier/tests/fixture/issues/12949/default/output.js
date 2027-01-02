for(f("abc" ? 1 : 2), f("abc" || x), f(!"abc"), "abc" || g(), (x || "abc") && g(); "";)g();
"abc" ? g() : h();
