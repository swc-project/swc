
var out = function (data) {
    var result = "";
    if (data.rows) {
        var collected = { ids: [] };
        var mirror = { ids: [] };
        data.rows.forEach(function (row) {
            row.forEach(function (cell) {
                var doubled = cell * 2;
                collected.ids.push(doubled);
                mirror.ids.push(doubled);
            });
        });
        result = collected.ids.join(",") + "|" + mirror.ids.join(",");
    }
    eval("");
    return result;
}({ rows: [[1, 2], [3, 4]] });
console.log(out);
