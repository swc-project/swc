//// [awaitUsingDeclarationsInForAwaitOf.2.ts]
// https://github.com/microsoft/TypeScript/issues/55555
async function test() {
    for await (await using of of of){}
    ;
}
