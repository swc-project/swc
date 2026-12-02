import { _ as _class_private_field_get } from "@swc/helpers/_/_class_private_field_get";
import { _ as _class_private_field_init } from "@swc/helpers/_/_class_private_field_init";
import { _ as _define_property } from "@swc/helpers/_/_define_property";
var _name = /*#__PURE__*/ new WeakMap(), _method = /*#__PURE__*/ new WeakMap();
class Selection {
    get() {
        return this;
    }
    constructor(){
        _class_private_field_init(this, _method, {
            get: get_method,
            set: void 0
        });
        _class_private_field_init(this, _name, {
            writable: true,
            value: "ok"
        });
        _define_property(this, "name", _class_private_field_get(this.get(), _name));
        _define_property(this, "selected", (()=>{
            var _this, _make;
            return (_this = _class_private_field_get(_make = make(), _method)) === null || _this === void 0 ? void 0 : _this.call(_make);
        })());
    }
}
function get_method() {
    return function() {
        return _class_private_field_get(this, _name);
    };
}
