var _foo = /*#__PURE__*/ _class_private_field_loose_key("_foo");
class Foo {
    test() {
        class Nested {
            test() {
                Object.prototype.hasOwnProperty.call(this, _foo);
            }
        }
        Object.prototype.hasOwnProperty.call(this, _foo);
    }
    constructor(){
        Object.defineProperty(this, _foo, {
            writable: true,
            value: 1
        });
    }
}
