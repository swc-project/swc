let receiver;
function make() {
    return receiver;
}

class Selection {
    value = receiver ? make().#method?.() : undefined;
    #value = receiver ? make().#method?.() : undefined;
    nested = receiver ? class {
        [make().#method?.()] = 42;
    } : null;

    constructor(name, onGet) {
        this.name = name;
        this.onGet = onGet;
    }

    get privateValue() {
        return this.#value;
    }

    get #method() {
        if (this.onGet) this.onGet();
        return function () {
            return this.name;
        };
    }
}

function checkValues(selection, name) {
    expect(selection.value).toBe(name);
    expect(selection.privateValue).toBe(name);
    const Nested = selection.nested;
    expect(new Nested()[name]).toBe(42);
}

const inner = new Selection("inner");
const outer = new Selection("outer", () => {
    const previous = receiver;
    receiver = inner;
    checkValues(new Selection("reentrant"), "inner");
    receiver = previous;
});

receiver = outer;
checkValues(new Selection("entry"), "outer");
