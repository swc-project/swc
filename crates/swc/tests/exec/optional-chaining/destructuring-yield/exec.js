function* defaults(getReceiver) {
    const [declared = getReceiver()?.method(yield "declaration")] = [];
    let assigned;
    [assigned = getReceiver()?.method(yield "assignment")] = [];
    const { key: renamed = getReceiver()?.method(yield "renamed") } = {};
    for (const [loop = getReceiver()?.method(yield "for-of")] of [[]]) {
        return [declared, assigned, renamed, loop];
    }
}

const receiver = {
    method(value) {
        expect(this).toBe(receiver);
        return value * 2;
    },
};
let calls = 0;
const iterator = defaults(() => {
    calls++;
    return receiver;
});

expect(iterator.next()).toEqual({ value: "declaration", done: false });
expect(iterator.next(1)).toEqual({ value: "assignment", done: false });
expect(iterator.next(2)).toEqual({ value: "renamed", done: false });
expect(iterator.next(3)).toEqual({ value: "for-of", done: false });
expect(iterator.next(4)).toEqual({ value: [2, 4, 6, 8], done: true });
expect(calls).toBe(4);
expect(defaults(() => null).next()).toEqual({
    value: [undefined, undefined, undefined, undefined],
    done: true,
});
