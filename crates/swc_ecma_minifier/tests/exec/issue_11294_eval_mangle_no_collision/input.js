
var out = function (chart) {
    var result = "";
    if (chart.series) {
        var first = { ids: [] };
        var second = { ids: [] };
        chart.series.forEach(function (item) {
            var id = item.split("-")[2];
            first.ids.push(id);
            second.ids.push(id);
        });
        result = first.ids.join(",") + "|" + second.ids.join(",");
    }
    eval("");
    return result;
}({ series: ["a-b-1", "a-b-2", "a-b-3"] });
console.log(out);
