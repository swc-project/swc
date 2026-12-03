//// [usingDeclarationsWithLegacyClassDecorators.3.ts]
System.register([
    "@swc/helpers/_/_ts_decorate"
], function(_export, _context) {
    "use strict";
    var C, _ts_decorate;
    _export("default", void 0);
    return {
        setters: [
            function(_ts_decorate_ns) {
                _ts_decorate = _ts_decorate_ns._;
            }
        ],
        execute: function() {
            using before = null;
            _export("default", C = class C {
            });
            C = _ts_decorate([
                dec
            ], C), _export("default", C), C;
        }
    };
});
