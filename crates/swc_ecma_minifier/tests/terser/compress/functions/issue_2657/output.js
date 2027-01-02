"use strict";
console.log(function() {
    return 42 || 42(), 42;
}());
