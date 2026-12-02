// `es2025` preserves ES2025 regex features, while lowering ES2026 `using`
// declarations.
export const duplicateNamedGroups = /(?<y>a)|(?<y>b)/;
export const modifiers = /(?i:a)b/;

export async function run(getResource) {
    using a = getResource();
    await using b = getResource();
    return [a, b];
}
