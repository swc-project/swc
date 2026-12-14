Same root cause as `issue_11294_eval_mangle_no_collision`, but with
nested callbacks (a `forEach` inside another `forEach`), exercising
several levels of per-unit maps that all must avoid the names assigned
by the top-level map under `eval`.
