(function () {
    var __proto__ = { marker: 1 };
    var o = { __proto__ };
    console.log(
        Object.getPrototypeOf(o) === Object.prototype,
        Object.prototype.hasOwnProperty.call(o, "__proto__"),
        o.__proto__ === __proto__,
        o.__proto__.marker
    );
})();