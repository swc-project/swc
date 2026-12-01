async function declare(getReceiver, wait, input) {
    const { items: [value = getReceiver()?.method(await wait())] } = {
        items: input,
    };
    return value;
}

function createAssigner(
    assign = async (getReceiver, wait, target) => (
        [target.value = getReceiver()?.method(await wait())] = [], target.value
    )
) {
    return assign;
}

const receiver = {
    method(value) {
        expect(this).toBe(receiver);
        return value * 2;
    },
};

(async () => {
    const getReceiver = () => receiver;
    const wait = () => Promise.resolve(21);
    const unexpected = () => {
        throw new Error("Unexpected default evaluation");
    };

    expect(await declare(getReceiver, wait, [])).toBe(42);
    expect(await declare(() => null, unexpected, [])).toBeUndefined();
    expect(await declare(unexpected, unexpected, [10])).toBe(10);

    const assign = createAssigner();
    expect(await assign(getReceiver, wait, {})).toBe(42);
    expect(await assign(() => null, unexpected, {})).toBeUndefined();
})();
