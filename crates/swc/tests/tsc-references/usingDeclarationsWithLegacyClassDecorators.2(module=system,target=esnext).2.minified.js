//// [usingDeclarationsWithLegacyClassDecorators.2.ts]
System.register([
    "@swc/helpers/_/_ts_decorate"
], function(_export, _context) {
    var C, _ts_decorate;
    return _export("C", void 0), {
        setters: [
            function(_ts_decorate_ns) {
                _ts_decorate = _ts_decorate_ns._;
            }
        ],
        execute: function() {
            using before = null;
            _export("C", C = class {
            }), _export("C", C = _ts_decorate([
                dec
            ], C));
        }
    };
});
