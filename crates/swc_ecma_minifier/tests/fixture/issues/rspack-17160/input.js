(() => {
    "use strict";
    const __esm = (initializers) => () =>
        initializers[Object.keys(initializers)[0]]();

    const initOffline = __esm({
        offline() {
            console.log("OFFLINE_PAYLOAD");
        },
    });

    var isOnline = "online" === "online";
    if (isOnline) {
        console.log("online");
    } else {
        initOffline();
    }
})();
