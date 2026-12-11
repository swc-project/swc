// The shape of `@aibee/crc-bmap@0.8.33`, bundled by esbuild and then by Rspack.
// `isOnline` is `process.env.CRC_BMAP_MODE === "online"` after the define.
(()=>{
    "use strict";
    var ManGlb, Arrow, man2_default, arrow_default, ManGlb2, Arrow2, Arrow3, __defProp = Object.defineProperty, __getOwnPropDesc = Object.getOwnPropertyDescriptor, __getOwnPropNames = Object.getOwnPropertyNames, __hasOwnProp = Object.prototype.hasOwnProperty, __esm = (fn, res)=>function() {
            return fn && (res = (0, fn[__getOwnPropNames(fn)[0]])(fn = 0)), res;
        }, __export = (target, all)=>{
        for(var name in all)__defProp(target, name, {
            get: all[name],
            enumerable: !0
        });
    }, __toCommonJS = (mod)=>((to, from, desc)=>{
            if (from && "object" == typeof from || "function" == typeof from) for (let key of __getOwnPropNames(from))__hasOwnProp.call(to, key) || void 0 === key || __defProp(to, key, {
                get: ()=>from[key],
                enumerable: !(desc = __getOwnPropDesc(from, key)) || desc.enumerable
            });
            return to;
        })(__defProp({}, "__esModule", {
            value: !0
        }), mod), online_exports = {};
    __export(online_exports, {
        Arrow: ()=>Arrow,
        ManGlb: ()=>ManGlb
    });
    var init_online = __esm({
        "online.js" () {
            ManGlb = "https://example.com/man.glb", Arrow = "https://example.com/arrow.png";
        }
    }), init_man2 = __esm({
        "man2.glb" () {
            man2_default = "OFFLINE_MAN_GLB";
        }
    }), init_arrow = __esm({
        "arrow.png" () {
            arrow_default = "OFFLINE_ARROW_PNG";
        }
    });
    __export({}, {
        Arrow: ()=>Arrow2,
        ManGlb: ()=>ManGlb2
    });
    console.log((init_online(), __toCommonJS(online_exports)).ManGlb, Arrow3 = (init_online(), __toCommonJS(online_exports)).Arrow);
})();
