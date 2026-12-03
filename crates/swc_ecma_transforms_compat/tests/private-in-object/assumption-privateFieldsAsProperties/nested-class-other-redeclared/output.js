var _foo = /*#__PURE__*/ _class_private_field_loose_key("_foo"), _bar = /*#__PURE__*/ _class_private_field_loose_key("_bar");
class Foo {
    test() {
        var _bar1 = /*#__PURE__*/ _class_private_field_loose_key("_bar");
        class Nested {
            test() {
                Object.prototype.hasOwnProperty.call(this, _foo);
                Object.prototype.hasOwnProperty.call(this, _bar1);
            }
            constructor(){
                Object.defineProperty(this, _bar1, {
                    writable: true,
                    value: 2
                });
            }
        }
        Object.prototype.hasOwnProperty.call(this, _foo);
        Object.prototype.hasOwnProperty.call(this, _bar);
    }
    constructor(){
        Object.defineProperty(this, _foo, {
            writable: true,
            value: 1
        });
        Object.defineProperty(this, _bar, {
            writable: true,
            value: 1
        });
    }
}
