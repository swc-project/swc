class Selection {
    constructor(name, onGet) {
        this.name = name;
        this.onGet = onGet;
    }

    get #method() {
        if (this.onGet) this.onGet();
        return function () {
            return this.name;
        };
    }

    expressionReader() {
        return make => make().#method?.();
    }

    blockReader() {
        return make => {
            return make().#method?.();
        };
    }
}

const inner = new Selection("inner");
for (const read of [inner.expressionReader(), inner.blockReader()]) {
    const outer = new Selection("outer", () => {
        expect(read(() => inner)).toBe("inner");
    });
    expect(read(() => outer)).toBe("outer");
}
