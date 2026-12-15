function _class_call_check(instance, Constructor) {
    if (!(instance instanceof Constructor)) {
        throw new TypeError("Cannot call a class as a function");
    }
}
function _defineProperties(target, props) {
    for (var i = 0; i < props.length; i++) {
        var descriptor = props[i];
        descriptor.enumerable = descriptor.enumerable || false;
        descriptor.configurable = true;
        if ("value" in descriptor) descriptor.writable = true;
        Object.defineProperty(target, descriptor.key, descriptor);
    }
}
function _create_class(Constructor, protoProps, staticProps) {
    if (protoProps) _defineProperties(Constructor.prototype, protoProps);
    if (staticProps) _defineProperties(Constructor, staticProps);
    return Constructor;
}
function _define_property(obj, key, value) {
    if (key in obj) {
        Object.defineProperty(obj, key, {
            value: value,
            enumerable: true,
            configurable: true,
            writable: true
        });
    } else {
        obj[key] = value;
    }
    return obj;
}
var ClassA = function ClassA() {
    "use strict";
    _class_call_check(this, ClassA);
    console.log('Class A');
};
var cls = function () {
    var ClassB = /*#__PURE__*/ function () {
        "use strict";
        function ClassB() {
            _class_call_check(this, ClassB);
            console.log('Claas B');
        }
        _create_class(ClassB, [
            {
                key: "it",
                value: function it() {
                    console.log('method it - start');
                    this.bb = new ClassB.MyA();
                    console.log('method it - end');
                }
            }
        ]);
        return ClassB;
    }();
    _define_property(ClassB, "MyA", ClassA);
    return ClassB;
}();
new cls().it();