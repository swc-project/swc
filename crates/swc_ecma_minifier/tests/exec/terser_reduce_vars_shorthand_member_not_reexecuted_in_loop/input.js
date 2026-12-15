(function () {
    var calls = 0;
    var source = {
        get value() {
            calls++;
            return { n: calls };
        },
    };
    var value = source.value;
    for (var i = 0; i < 3; i++) {
        console.log(({ value }).value.n);
    }
    console.log(calls);
})();