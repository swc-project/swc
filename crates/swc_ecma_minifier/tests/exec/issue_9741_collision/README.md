Test that `unsafe_hoist_static_method_alias` properly handles variable name
collisions. When a variable already exists with the same name as the alias
would have, the hoisting should either use a different name or skip
hoisting.
