import { _ as _class_private_field_get } from "@swc/helpers/_/_class_private_field_get";
import { _ as _class_private_field_init } from "@swc/helpers/_/_class_private_field_init";
import { _ as _class_private_field_set } from "@swc/helpers/_/_class_private_field_set";
import { _ as _class_private_method_get } from "@swc/helpers/_/_class_private_method_get";
import { _ as _class_private_method_init } from "@swc/helpers/_/_class_private_method_init";
import { _ as _class_static_private_method_get } from "@swc/helpers/_/_class_static_private_method_get";
import { _ as _define_property } from "@swc/helpers/_/_define_property";
var _b = /*#__PURE__*/ new WeakMap(), _m = /*#__PURE__*/ new WeakSet(), _g = /*#__PURE__*/ new WeakMap();
export class WithPrivateMethod {
    run() {
        _class_private_field_set(this, _g, _class_private_field_get(this, _g) + 1);
        return _class_private_field_get(this, _g);
    }
    constructor(){
        _class_private_method_init(this, _m);
        _class_private_field_init(this, _g, {
            get: get_g,
            set: set_g
        });
        _define_property(this, "a", _class_private_method_get(this, _m, m).call(this));
        _class_private_field_init(this, _b, {
            writable: true,
            value: _class_private_method_get(this, _m, m).call(this)
        });
    }
}
_define_property(WithPrivateMethod, "s", _class_static_private_method_get(WithPrivateMethod, WithPrivateMethod, sm).call(WithPrivateMethod));
function m() {
    return 1;
}
function sm() {
    return 2;
}
function get_g() {
    return _class_private_field_get(this, _b);
}
function set_g(v) {
    _class_private_field_set(this, _b, v);
}
