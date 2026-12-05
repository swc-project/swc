var _foo = /*#__PURE__*/ _class_private_field_loose_key("_foo");
class Foo {
    test(other) {
        return Object.prototype.hasOwnProperty.call(other, _foo);
    }
    constructor(){
        Object.defineProperty(this, _foo, {
            get: get_foo,
            set: void 0
        });
    }
}
function get_foo() {}
