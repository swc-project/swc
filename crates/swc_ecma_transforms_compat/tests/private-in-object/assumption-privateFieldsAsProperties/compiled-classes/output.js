var _foo = /*#__PURE__*/ _class_private_field_loose_key("_foo"), _bar = /*#__PURE__*/ _class_private_field_loose_key("_bar");
let Foo = /*#__PURE__*/ function() {
    "use strict";
    function Foo() {
        _class_call_check(this, Foo);
        Object.defineProperty(this, _bar, {
            writable: true,
            value: "bar"
        });
    }
    _create_class(Foo, [
        {
            key: "test",
            value: function test() {
                return Object.prototype.hasOwnProperty.call(this, _bar);
            }
        }
    ], [
        {
            key: "test",
            value: function test() {
                return Foo === Foo;
            }
        }
    ]);
    return Foo;
}();
Object.defineProperty(Foo, _foo, {
    writable: true,
    value: "foo"
});
