//// [usingDeclarationsWithLegacyClassDecorators.1.ts]
System.register([
    "@swc/helpers/_/_ts_decorate"
], function(_export, _context) {
    "use strict";
    var C, _ts_decorate;
    return {
        setters: [
            function(_ts_decorate_ns) {
                _ts_decorate = _ts_decorate_ns._;
            }
        ],
        execute: function() {
            using before = null;
            C = class C {
            };
            C = _ts_decorate([
                dec
            ], C);
        }
    };
});
