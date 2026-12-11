for (using x = null; false; );
for (using y                    = null; false; );

async function f() {
  for (await using x = null; false; );
  for (await using y                         = null; false; );
}
