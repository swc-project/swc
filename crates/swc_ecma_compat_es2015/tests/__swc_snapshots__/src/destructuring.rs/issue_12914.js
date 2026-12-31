let a, b;
function f(d1) {
    var ref;
    for (var ref1 of d1){
        ref = _sliced_to_array(ref1, 2), a = ref[0], b = ref[1], ref;
        g(a);
    }
}
var ref;
for(var ref1 in obj){
    ref = _sliced_to_array(ref1, 2), a = ref[0], b = ref[1], ref;
    g(a, b);
}
var ref2;
for (var ref3 of d){
    ref2 = ref3, a = ref2.a, b = ref2.b, ref2;
    g(a, b);
}
var ref4;
for(var ref5 in obj){
    ref4 = ref5, a = ref4.a, b = ref4.b, ref4;
    g(a, b);
}
async function fa(d1) {
    var ref;
    for await (var ref1 of d1){
        ref = _sliced_to_array(ref1, 2), a = ref[0], b = ref[1], ref;
        g(a, b);
    }
}
var ref6;
if (cond) for (var ref7 of d){
    ref6 = _sliced_to_array(ref7, 2), a = ref6[0], b = ref6[1], ref6;
    g(a);
}
var ref8;
label: for (var ref9 of d){
    ref8 = _sliced_to_array(ref9, 2), a = ref8[0], b = ref8[1], ref8;
    g(a);
}
var ref10;
for (var ref11 of x){
    ref10 = _sliced_to_array(ref11, 2), a = ref10[0], b = ref10[1], ref10;
    var ref12;
    for (var ref13 of b){
        ref12 = _sliced_to_array(ref13, 2), c = ref12[0], d = ref12[1], ref12;
        g(a, c, d);
    }
}
let ref14 = 42;
var ref15;
for (var ref16 of d){
    ref15 = _sliced_to_array(ref16, 2), a = ref15[0], b = ref15[1], ref15;
    g(ref14, a, b);
}
for (x of d){
    g(x);
}
for (obj.prop of d){
    g(obj.prop);
}
for(obj.prop in d){
    g(obj.prop);
}
