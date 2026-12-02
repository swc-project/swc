//// [awaitUsingDeclarationsInForOf.4.ts]
// https://github.com/microsoft/TypeScript/issues/55555
{
    for (await using of of of){}
    ;
}
