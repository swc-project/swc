var _foo = /*#__PURE__*/ _class_private_field_loose_key("_foo");
class Foo {
    test() {
        var _foo1 = /*#__PURE__*/ _class_private_field_loose_key("_foo");
        class Nested {
            test() {
                Object.prototype.hasOwnProperty.call(this, _foo1);
            }
            constructor(){
                Object.defineProperty(this, _foo1, {
                    writable: true,
                    value: 2
                });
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
