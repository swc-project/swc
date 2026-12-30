var a = "FAIL";
try {
    throw 1;
} catch (b) {
    (void 0) && (void 0)();
    b && (a = "PASS");
}
console.log(a);
