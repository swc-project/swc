// The shape of `@aibee/crc-bmap@0.8.33`, bundled by esbuild and then by Rspack.
// `isOnline` is `process.env.CRC_BMAP_MODE === "online"` after the define.
(() => {
    "use strict";
    var __defProp = Object.defineProperty;
    var __getOwnPropDesc = Object.getOwnPropertyDescriptor;
    var __getOwnPropNames = Object.getOwnPropertyNames;
    var __hasOwnProp = Object.prototype.hasOwnProperty;
    var __esm = (fn, res) =>
        function __init() {
            return fn && (res = (0, fn[__getOwnPropNames(fn)[0]])((fn = 0))), res;
        };
    var __export = (target, all) => {
        for (var name in all)
            __defProp(target, name, { get: all[name], enumerable: true });
    };
    var __copyProps = (to, from, except, desc) => {
        if ((from && typeof from === "object") || typeof from === "function") {
            for (let key of __getOwnPropNames(from))
                if (!__hasOwnProp.call(to, key) && key !== except)
                    __defProp(to, key, {
                        get: () => from[key],
                        enumerable:
                            !(desc = __getOwnPropDesc(from, key)) || desc.enumerable,
                    });
        }
        return to;
    };
    var __toCommonJS = (mod) =>
        __copyProps(__defProp({}, "__esModule", { value: true }), mod);

    var online_exports = {};
    __export(online_exports, {
        Arrow: () => Arrow,
        ManGlb: () => ManGlb,
    });
    var ManGlb, Arrow;
    var init_online = __esm({
        "online.js"() {
            "use strict";
            ManGlb = "https://example.com/man.glb";
            Arrow = "https://example.com/arrow.png";
        },
    });

    var man2_default;
    var init_man2 = __esm({
        "man2.glb"() {
            man2_default = "OFFLINE_MAN_GLB";
        },
    });
    var arrow_default;
    var init_arrow = __esm({
        "arrow.png"() {
            arrow_default = "OFFLINE_ARROW_PNG";
        },
    });

    var offline_exports = {};
    __export(offline_exports, {
        Arrow: () => Arrow2,
        ManGlb: () => ManGlb2,
    });
    var ManGlb2, Arrow2;
    var init_offline = __esm({
        "offline.js"() {
            "use strict";
            init_man2();
            init_arrow();
            ManGlb2 = man2_default;
            Arrow2 = arrow_default;
        },
    });

    var isOnline = "online" === "online";
    var ManGlb3;
    if (isOnline) {
        ManGlb3 = (init_online(), __toCommonJS(online_exports)).ManGlb;
    } else {
        ManGlb3 = (init_offline(), __toCommonJS(offline_exports)).ManGlb;
    }
    var Arrow3;
    if (isOnline) {
        Arrow3 = (init_online(), __toCommonJS(online_exports)).Arrow;
    } else {
        Arrow3 = (init_offline(), __toCommonJS(offline_exports)).Arrow;
    }

    console.log(ManGlb3, Arrow3);
})();
