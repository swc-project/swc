// A disposer throws while another error is in flight. The lowered code must
// wrap both errors in a `SuppressedError` instead of failing with a
// `ReferenceError` from the inlined `_ts_dispose_resources` helper.
function syncCase() {
  try {
    using res = {
      [Symbol.dispose]() {
        throw new Error("dispose");
      },
    };
    throw new Error("body");
  } catch (e) {
    console.log(e.name, e.error.message, e.suppressed.message);
  }
}

async function asyncCase() {
  try {
    await using res = {
      async [Symbol.asyncDispose]() {
        throw new Error("async dispose");
      },
    };
    throw new Error("async body");
  } catch (e) {
    console.log(e.name, e.error.message, e.suppressed.message);
  }
}

syncCase();
asyncCase();
