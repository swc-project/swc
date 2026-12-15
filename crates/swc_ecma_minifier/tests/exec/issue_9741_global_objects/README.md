Test that `unsafe_hoist_global_objects_alias` hoists global constructors
like Map, Set, Promise, etc. to local variables when used multiple times.
