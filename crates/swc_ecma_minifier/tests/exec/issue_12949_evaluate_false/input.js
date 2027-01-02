const calls = [];
function record(value) {
    calls.push(value);
    return value;
}
record("abc" ? 1 : 2);
record("" ? 1 : 2);
record("abc" || record("skipped"));
record("" && record("skipped"));
record(!"abc");
if (!"abc") record("skipped");
if (record(false) || "abc") record("then");
while ("") record("skipped");
do record("once"); while ("");
if ("abc") record("yes"); else record("no");
console.log(JSON.stringify(calls));
