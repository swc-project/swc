//// [awaitUsingDeclarationsInFor.ts]
import { _ as _async_to_generator } from "@swc/helpers/_/_async_to_generator";
import { _ as _define_property } from "@swc/helpers/_/_define_property";
import { _ as _ts_add_disposable_resource } from "@swc/helpers/_/_ts_add_disposable_resource";
import { _ as _ts_dispose_resources } from "@swc/helpers/_/_ts_dispose_resources";
import { _ as _ts_generator } from "@swc/helpers/_/_ts_generator";
function main() {
    return _async_to_generator(function() {
        var env, d1, d2, d3, d4, e, result;
        return _ts_generator(this, function(_state) {
            switch(_state.label){
                case 0:
                    env = {
                        stack: [],
                        error: void 0,
                        hasError: false
                    };
                    _state.label = 1;
                case 1:
                    _state.trys.push([
                        1,
                        2,
                        3,
                        6
                    ]);
                    d1 = _ts_add_disposable_resource(env, _define_property({}, Symbol.dispose, function() {}), true), d2 = _ts_add_disposable_resource(env, _define_property({}, Symbol.asyncDispose, function() {
                        return _async_to_generator(function() {
                            return _ts_generator(this, function(_state) {
                                return [
                                    2
                                ];
                            });
                        })();
                    }), true), d3 = _ts_add_disposable_resource(env, null, true), d4 = _ts_add_disposable_resource(env, undefined, true);
                    for(;;){}
                    return [
                        3,
                        6
                    ];
                case 2:
                    e = _state.sent();
                    env.error = e;
                    env.hasError = true;
                    return [
                        3,
                        6
                    ];
                case 3:
                    result = _ts_dispose_resources(env);
                    if (!result) return [
                        3,
                        5
                    ];
                    return [
                        4,
                        result
                    ];
                case 4:
                    _state.sent();
                    _state.label = 5;
                case 5:
                    return [
                        7
                    ];
                case 6:
                    return [
                        2
                    ];
            }
        });
    })();
}
