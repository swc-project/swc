const DATA = "{\"theme\":\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\"}";
const getDefaults = () => JSON.parse(DATA);

export const resolve = (input) => {
    if (input === void 0) return { config: getDefaults() };
    if (typeof input === "function") return { config: input(getDefaults()) };
    return { config: Object.assign(getDefaults(), input) };
};

console.log(JSON.stringify(resolve()));
console.log(JSON.stringify(resolve((c) => ({ ...c, wrapped: true }))));
console.log(JSON.stringify(resolve({ extra: 1 })));

const getInlineDefaults = () => JSON.parse("{\"theme\":\"yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy\"}");

export const resolveInline = (input) => {
    if (input === void 0) return { config: getInlineDefaults() };
    if (typeof input === "function") return { config: input(getInlineDefaults()) };
    return { config: Object.assign(getInlineDefaults(), input) };
};

console.log(JSON.stringify(resolveInline()));
console.log(JSON.stringify(resolveInline((c) => ({ ...c, wrapped: true }))));
console.log(JSON.stringify(resolveInline({ extra: 1 })));
