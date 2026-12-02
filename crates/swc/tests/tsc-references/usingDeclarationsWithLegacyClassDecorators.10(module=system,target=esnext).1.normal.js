//// [usingDeclarationsWithLegacyClassDecorators.10.ts]
System.register([
    "@swc/helpers/_/_ts_decorate"
], function(_export, _context) {
    "use strict";
    var _class, _ts_decorate;
    _export("default", void 0);
    return {
        setters: [
            function(_ts_decorate_ns) {
                _ts_decorate = _ts_decorate_ns._;
            }
        ],
        execute: function() {
            _export("default", _class = class _class {
            });
            _class = _ts_decorate([
                dec
            ], _class), _export("default", _class), _class;
            using after = null;
        }
    };
});
