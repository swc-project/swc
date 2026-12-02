class BaseSelection {
    constructor(receiver) {
        this.receiver = receiver;
    }

    readReceiver() {
        return this.receiver;
    }
}

class PublicSelection extends BaseSelection {
    value = ([this.result = this.readReceiver()?.method?.()] = [], this.result);
}

class PrivateSelection extends BaseSelection {
    #value = ([this.result = this.readReceiver()?.method?.()] = [], this.result);

    get value() {
        return this.#value;
    }
}

function checkReentry(Selection) {
    const inner = {
        name: "inner",
        method() {
            return this.name;
        },
    };
    const outer = {
        name: "outer",
        get method() {
            expect(new Selection(inner).value).toBe("inner");
            return inner.method;
        },
    };

    expect(new Selection(outer).value).toBe("outer");
}

checkReentry(PublicSelection);
checkReentry(PrivateSelection);
