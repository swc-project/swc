globalThis.value = "ok";

function f(read) {
    const result = read();
    delete globalThis.value;
    return result;
}

console.log(f(() => globalThis.value), "value" in globalThis);
