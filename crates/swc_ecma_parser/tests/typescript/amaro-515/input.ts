for (using x = null; false; );
for (using y: Disposable | null = null, z: Disposable | null = null; false; );

async function f() {
  for (await using x = null; false; );
  for (await using y: AsyncDisposable | null = null; false; );
}
