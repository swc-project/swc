"use strict";

function unused(object, { value = object?.[this.key] }) {
    return value;
}

function redeclared({ value }) {
    var value = 2;
    return value;
}

function read({ value = this.get()?.name }, capture = () => value) {
    var value = "body";
    return [capture(), value];
}

const receiver = { get() { return { name: "parameter" }; } };

expect(redeclared({ value: 1 })).toBe(2);
expect(read.call(receiver, {})).toEqual(["parameter", "body"]);

function empty() {
    return null;
}

class Derived extends Object {
    constructor(value = empty()?.[this.key]) {
        super();
        this.value = value;
    }
}

expect(new Derived().value).toBeUndefined();
