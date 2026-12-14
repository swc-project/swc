
async function classify(code) {
    switch (code) {
        case "66":
            return 1;
        case "0":
            break;
        default:
            return 1;
    }

    return 2;
}

(async () => {
    console.log(await classify("66"));
    console.log(await classify("0"));
    console.log(await classify("x"));
})();
