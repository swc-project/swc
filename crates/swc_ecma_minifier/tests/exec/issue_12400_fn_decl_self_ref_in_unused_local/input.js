
        (function () {
            function handler() {
                var self = handler;
                console.log("called");
            }
            setTimeout(handler, 0);
        })();
        