let calls = 0;

function* read({ value = this.get()?.name }) {
    yield value;
}

function readDefault({ value = this.get()?.name }) {
    return value;
}

const receiver = {
    get() {
        calls++;
        return { name: "ok" };
    },
};

expect(readDefault.call(receiver, {})).toBe("ok");
calls = 0;
const result = read.call(receiver, {});
expect(calls).toBe(1);
expect(result.next().value).toBe("ok");
