Regression test for #11294.

The compressor's scalar replacement rewrites `var x = { ids: [] }; x.ids`
into a synthetic `var x_ids = []` whose binding isn't covered by the
mangler's `eval` bypass. With `eval` present, the top-level map and the
eval-free callback's per-unit map were built with independent reverse
maps, so both reused the same Base54 names and collided. This input both
triggers the scalar replacement (vars inside the `if` block) and contains
`eval`, so a regression reintroduces the collision and breaks runtime.
