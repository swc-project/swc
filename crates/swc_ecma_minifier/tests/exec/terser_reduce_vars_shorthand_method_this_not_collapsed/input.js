(function () {
    var fn = function () {
        return this.x;
    };
    console.log(({ fn, x: "PASS" }).fn());
})();