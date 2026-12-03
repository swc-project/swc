export async function f(xs) {
    outer: for await (using x of xs) {
        continue outer;
    }
}
