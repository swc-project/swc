(function () {
    function foo() {
        return "PASS";
    }
    var o = { foo };
    console.log(o.foo === foo, o.foo());
})();