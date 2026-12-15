
        (function () {
            class Widget {
                render() {
                    var self = Widget;
                    console.log("rendered");
                }
            }
            setTimeout(function () { new Widget().render(); }, 0);
        })();
        