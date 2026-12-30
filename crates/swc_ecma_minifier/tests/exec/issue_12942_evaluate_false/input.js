var calls = [];
function f(v) {
    calls.push(v);
}
function g() {
    calls.push("g");
}
f("abc".length);
f("abc" === "b");
f("abc" == "b");
f(1 + 2);
f(-1);
f(void "x");
if ("abc" === "1") g();
if ("abc" === "abc") g();
f(true && "yes");
f(false || "no");
console.log(JSON.stringify(calls));
