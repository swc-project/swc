// `es2026` preserves both ES2025 regex features and ES2026 `using`
// declarations.
export const duplicateNamedGroups = /(?<y>a)|(?<y>b)/;
export const modifiers = /(?i:a)b/;
export async function run(getResource) {
    using a = getResource();
    await using b = getResource();
    return [
        a,
        b
    ];
}
