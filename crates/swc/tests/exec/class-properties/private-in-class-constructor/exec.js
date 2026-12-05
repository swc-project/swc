// The class constructor itself does not have instance private names.
class C {
    #v = 1;
    #m() {}
    get #a() {
        return 1;
    }
    static brandField(obj) {
        return #v in obj;
    }
    static brandMethod(obj) {
        return #m in obj;
    }
    static brandAccessor(obj) {
        return #a in obj;
    }
    static brandSelf() {
        return #v in C;
    }
}

console.log(C.brandField(C), C.brandField(new C()));
expect(C.brandField(C)).toBe(false);
expect(C.brandMethod(C)).toBe(false);
expect(C.brandAccessor(C)).toBe(false);
expect(C.brandField(new C())).toBe(true);
expect(C.brandMethod(new C())).toBe(true);
expect(C.brandAccessor(new C())).toBe(true);
expect(C.brandField({})).toBe(false);
expect(C.brandSelf()).toBe(false);

class S {
    static #s = 1;
    static #sm() {}
    #i = 1;
    static check(obj) {
        return [#s in obj, #sm in obj, #i in obj];
    }
}
expect(S.check(S)).toEqual([true, true, false]);
expect(S.check(new S())).toEqual([false, false, true]);
