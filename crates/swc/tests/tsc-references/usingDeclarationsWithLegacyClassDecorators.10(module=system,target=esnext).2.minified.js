//// [usingDeclarationsWithLegacyClassDecorators.10.ts]
System.register([
    "@swc/helpers/_/_ts_decorate"
], function(_export, _context) {
    var _class, _ts_decorate;
    return _export("default", void 0), {
        setters: [
            function(_ts_decorate_ns) {
                _ts_decorate = _ts_decorate_ns._;
            }
        ],
        execute: function() {
            _export("default", _class = class {
            }), _export("default", _class = _ts_decorate([
                dec
            ], _class));
            using after = null;
        }
    };
});
