let a, b;
function f(d) {
    var ref;
    for (var ref1 of d){
        ref = _sliced_to_array(ref1, 2), a = ref[0], b = ref[1], ref;
        g(a);
    }
    var ref2;
    for(var ref3 in d){
        ref2 = ref3, a = ref2.a, b = ref2.b, ref2;
        g(b);
    }
}
