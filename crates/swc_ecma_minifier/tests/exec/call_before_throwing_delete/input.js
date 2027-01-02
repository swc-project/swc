function f(log) {
    "use strict";
    var value = log("effect");
    delete (function () {}).prototype;
    return value;
}

try {
    f(console.log);
} catch (e) {
    console.log(e.name);
}
