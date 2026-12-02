const inner = {
    name: "inner",
    method() {
        return this.name;
    },
};

function checkReentry(select) {
    const outer = {
        name: "outer",
        get method() {
            expect(select(() => inner)).toBe("inner");
            return inner.method;
        },
    };
    expect(select(() => outer)).toBe("outer");
}

checkReentry(function (make, value = make()?.method?.()) {
    return value;
});
checkReentry((make, [value = make()?.method?.()] = []) => value);
checkReentry(function (make, { value = make()?.method?.() } = {}) {
    return value;
});
checkReentry(function (
    make,
    { [make()?.method?.()]: value } = { inner: "inner", outer: "outer" }
) {
    return value;
});

class Selection {
    constructor(make, { value = make()?.method?.() } = {}) {
        this.value = value;
    }
}

checkReentry(make => new Selection(make).value);
