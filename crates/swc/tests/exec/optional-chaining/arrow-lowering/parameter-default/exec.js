function read({ value = this.get()?.name }) {
    return value;
}

function readArgument({ value = arguments[0].get()?.name }) {
    return value;
}

const receiver = {
    get() {
        return { name: "ok" };
    },
};

expect(read.call(receiver, {})).toBe("ok");
expect(read.call({ get: () => null }, {})).toBeUndefined();
expect(readArgument(receiver)).toBe("ok");
