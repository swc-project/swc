# Private native addon carriers

This private implementation packages an already stripped native addon into a
single target carrier for issue #12273. The npm release workflow finalizes and
verifies carriers before uploading artifacts, then checks the complete release
before publishing. The existing raw addon build, generated JS/DTS, package names,
and sibling `swc` executable are not changed.

## Build contract

Run the host packer **after the final raw-addon strip/signing steps**:

```sh
cargo run -p swc_native_addon_pack -- \
  --input /absolute/final-stripped.node --output /absolute/payload.swcn \
  --target x86_64-unknown-linux-gnu
SWC_NATIVE_BINDING_PAYLOAD=/absolute/payload.swcn \
  cargo build -p binding_native_addon --release --features embedded-payload \
  --target x86_64-unknown-linux-gnu
```

`SWC_NATIVE_BINDING_PAYLOAD` is a build input, not a runtime cache setting.
The packer records the carrier target, and the build script requires it to match
Cargo's `TARGET` before validating and snapshotting it into `OUT_DIR`. Without the explicit
feature, the crate can participate in workspace checks but has no usable payload;
loading that development carrier throws an error. An enabled build without a
valid payload fails. No unpublished napi-rs dependency is needed.

The carrier allowlist is x86_64/aarch64 on Apple Darwin, Windows MSVC, and Linux
GNU/musl. Other npm targets stay raw. Release integration stages,
strips/signs, validates, and size-checks the completed carrier before atomically
replacing only the selected `.node` artifact. A carrier that is not smaller than
the stripped addon must fail that integration step. Never strip or otherwise
modify the raw bytes after packing them.

The generated build input retains the complete payload in a mapped read-only
section (`.swc_native` on ELF, `__TEXT,__swc_native` on Mach-O, and `.swcn`
on PE). This keeps final-artifact inspection independent of optimizer decisions
about constant header reads. It does not change the version 1 payload format.
The host `swc-native-addon-verify` binary validates that section, target, exports,
decoded bytes, and size. `--raw` compares against the final stripped input;
`--extract` creates a new verified comparison image; `--replace` requires
`--raw` and atomically replaces only that verified `.node` destination.

The build also retains private runtime integrity metadata in `.swc_integrity`
(ELF), `__TEXT,__swc_integrity` (Mach-O), or `.swci` (PE). Its 136 bytes contain
`SWCNB3V1`, the complete 96-byte v1 header, and a 32-byte BLAKE3 digest derived
from SHA-512-verified raw bytes. Runtime decoding and cache reads bind that
metadata to the payload header before verifying every byte with BLAKE3 1.5.4.
The final artifact verifier checks both digests against the decoded image.
Ordinary payload decoding and `Header::verify` retain their SHA-512 defaults;
npm artifacts, reports, and cache filenames keep their SHA-512 identities.

See [the release and user guide](../../docs/native-addon-carriers.md) for artifact
contracts, the shared publishing gate, and CI measurements.

## Version 1 format

All integers are little-endian, independent of Rust layout and target byte order.

| Offset | Bytes | Field |
| --- | --- | --- |
| 0 | 8 | ASCII `SWCNZSTD` |
| 8 | 2 | Version, `1` |
| 10 | 2 | Header size, `96` |
| 12 | 1 | Supported carrier target identifier |
| 13 | 3 | Reserved, all zero |
| 16 | 8 | Exact compressed frame length |
| 24 | 8 | Exact raw addon length |
| 32 | 64 | SHA-512 of the raw addon |
| 96 | variable | One zstd frame |

The packer uses level 22 for raw addons of at least 8 MiB, with long-distance
matching, `HashLog(20)`, `SearchLog(8)`, and a window capped at 64 MiB. Smaller
addons retain level 16. The compression level is a build policy, not a new
format version; existing version-1 frames remain readable.

Both lengths must be nonzero and at most 2 GiB. The zstd frame must declare the
same raw size and cannot use a dictionary, skippable frame, concatenated frames,
or trailing bytes. Decoding bounds the window by the declared output size.
For outputs of at most 64 MiB whose frame window covers the complete output,
the decoder allocates the complete decoded image and reuses it as the history
buffer. This 64 MiB cap applies to the output buffer, not total process memory.
Larger outputs and legacy frames with smaller history windows retain streaming
through a fixed-size output buffer rather than reserving the complete raw size.
Length, digest, and native magic validation finish before publication.
ELF/Mach-O magic is checked, and PE requires a bounded DOS offset and `PE\0\0`
signature, not merely `MZ`. The OS loader remains responsible for complete image
format, architecture, dynamic dependencies, and signing validation.

The digest proves equality with the trusted installed carrier's raw addon. It
does not authenticate an untrusted carrier or defend against a process with the
same user's ability to modify arbitrary code files. Corrupt cache contents are
never treated as executable code merely because their filename is a digest.

## Runtime and cache

The carrier resolves its own image using `dladdr` on Unix and
`GetModuleHandleExW`/`GetModuleFileNameW` on Windows. Payload bytes come from the
mapped image, not a pathname that another process might have replaced already.
No N-API 9 path API is used. Only original N-API error functions are required, and
the advertised N-API version is 3, matching the existing bindings. Package Node
minimums remain core 10, minifier 12, HTML 14, and React Compiler 20.

Node 10.0 also needs the original constructor-based `napi_module_register` hook;
exporting `napi_register_module_v1` alone is insufficient on that runtime. The
constructor only registers a static descriptor. It does no decoding or file IO,
and the normal initializer still forwards the exact raw registration call.

The raw initializer receives the original environment and exports pointers. Its
result is returned unchanged, including a distinct exports object or null with a
pending exception. Initialization failures throw `ERR_SWC_NATIVE_*` errors with
operation/path context and remediation; they do not return empty exports. Loaded
libraries remain resident for the process lifetime because callbacks can outlive
registration or any one Node environment. Initialization locks are released
before invoking addon registration.

`SWC_NATIVE_BINDING_CACHE` selects the materialization mode and cache root:

| Value | Behavior |
| --- | --- |
| Unset or empty | User-isolated, content-addressed user cache |
| `0` | Temporary materialization only in the user cache; never self-replace the carrier |
| Absolute directory | Custom root; fall back to the user cache if unusable |
| Any other relative value | Throw a configuration error |

On Unix, `SWC_NATIVE_BINDING_CACHE_SKIP_SECURITY_CHECK=1` skips the ownership,
permission, and symlink checks on the cache root and every ancestor. It also
skips the `0700` mode check on the `swc-native-<uid>` and `v1` directories, for
filesystems such as FUSE sandboxes that report every directory as `0777` and
ignore `chmod`. Those directories must still be real directories, not symlinks,
owned by the current user. Unset, empty, and all other values retain every
check. Windows ignores this variable.
The opt-out applies to default and custom roots, fallback roots, and temporary
mode. For example, an isolated Jenkins executor can use:

```sh
SWC_NATIVE_BINDING_CACHE_SKIP_SECURITY_CHECK=1 \
    SWC_NATIVE_BINDING_CACHE=/absolute/jenkins/cache node build.js
```

Use this only when all root components are trusted: another user with access
to replace an ancestor could redirect the verified addon path before loading.
The root must still be absolute and writable on an executable filesystem.
Namespace directory type and ownership, cache-file checks, payload and
cache-image integrity verification, locking, and atomic publication remain
enforced. Every materialized image is verified over all bytes against the
SHA-512-derived digest before it is loaded, so integrity does not rely on
directory modes. With the mode check skipped, a process that can write the
namespace could still swap the file after verification, so use the option only
where the whole tree is private to the build. Symlinked namespace directories
remain unacceptable.

The default user cache avoids hardened system temporary mounts that are `noexec`;
Linux rejects a user cache mounted `noexec` before attempting to load from it.
Windows first uses `%LOCALAPPDATA%\swc`. If resolving or using that cache fails,
it retries `%USERPROFILE%\.swc-cache`, then `%ProgramData%`, for cache errors
only, including in mode `0` and after a custom root fails. All three paths
must be absolute and pass the same ownership, ACL, and reparse-point checks.
The shared application-data root holds the existing protected
`swc-native-<user SID>/v1` namespace. LocalAppData and the profile may grant
another account replacement rights; the shared fallback preserves validation
without changing either root's ACL. A usable cache does not consult later
candidates. If no candidate is safe and writable, the error includes all three
causes and recommends setting `SWC_NATIVE_BINDING_CACHE` to a safe absolute
directory. Payload or cleanup-helper integrity failures never trigger another
cache candidate.
Under every persistent root, entries live in `swc-native-<effective UID or user
SID>/v1/<128 hexadecimal SHA-512 digits>.node`. Unix directories are owner-only;
Windows directories have protected owner/SYSTEM DACLs. Ancestor directories
may also belong to Administrators or TrustedInstaller. Effective untrusted
replacement grants are rejected with their directory and SID; inheritance-only
ACEs are checked at the descendants to which they apply. DELETE grants on a
volume or share root are allowed because that root cannot itself be removed.
The opened directory's volume-relative path must identify the actual root.
A directory-backed drive alias, such as SUBST, does not qualify for this exception.
DELETE grants on non-root ancestors remain unsafe. Root grants that allow child
deletion, DACL changes, or ownership changes are still rejected, including full
control grants. Unsafe cache files,
symlinks/reparse points inside the private namespace, and (unless explicitly
opted out on Unix) roots with an unsafe ancestor are rejected. A normal corrupt
regular entry is replaced with newly decoded, verified bytes. If both custom
and default roots fail, the loader throws rather than silently loading
unverified data.

Every cache hit is checked for native magic, length, and BLAKE3 over the entire
file. On x64 macOS, verification batches use at most 32 MiB of temporary scratch
memory to avoid repeated worker dispatch under Rosetta; larger images still
stream in bounded batches. The SHA-512 cache key remains unchanged. Per-digest OS
file locks coordinate checking, repair, publication, and native loading. Writers
use unique staging files in the destination directory, write and verify them,
then rename atomically. Canonical entries are never truncated in place. Closing
the lock handle releases coordination after failures or process death, without
stale PID locks. Staging files abandoned by abrupt termination are never cache
hits; they may be removed when the owning user cleans the temporary directory.
Cache publication does not force durable storage: missing or damaged entries
after power loss are rebuilt after full-byte verification. Installed-carrier
replacement retains its file and directory durability flushes.
Each persistent namespace retains at most three inactive-or-current raw addon
images. A short namespace lock coordinates eviction with per-digest locks, so
an image being loaded is deferred until a later materialization.

In mode `0`, each materialization has a unique process-prefixed filename. Unix
unlinks it after successful `dlopen` while retaining the mapped library. Windows
closes the writable decoder handle and starts an embedded native cleanup worker
before loading. The worker waits for EOF on a private pipe and retries deletion
for up to ten seconds while Windows releases the mapped image. The pipe closes
on both normal and forced process termination; Rust destructors are not required.
The small helper executable persists in the private cache, is verified over all
bytes before each launch, and requires no shell or additional installed runtime.
The worker is used only for temporary images, not persistent cache hits. If an
external process keeps the image mapped beyond the retry limit, or terminates
the cleanup worker too, the temporary file can remain for manual cache cleanup.

## Transparent filesystem compression

On writable btrfs, persistent modes first try self-replacement. The macOS
loader instead uses the verified cache directly, before even resolving the
carrier path: synchronous APFS recompression and decoding a second image make
the first load after installation unnecessarily expensive. macOS retains the
zstd carrier and a separate uncompressed cache image, trading disk space for
startup latency.
Cache verification, repair, and temporary mode are unchanged. The low-level APFS
replacement helper remains available for explicit filesystem tests; it is not
part of normal macOS loading.

When self-replacement is attempted, only a completed compressed staging file
beside the carrier is atomically renamed into place. The original mapped inode
is never modified. The current process loads a
separate verified temporary image, avoiding recursive lookup of the already
mapped carrier. Competing first loads lock the original inode and recheck its
identity before replacement. Hardlinked or differently owned images use the
cache path instead. Package-manager updates do not participate in these advisory
locks, so replacement remains a best-effort optimization of a stable installation.

APFS uses Apple's installed `/usr/bin/ditto --hfsCompression` on staging files,
then verifies transparent readback and `UF_COMPRESSED`. btrfs sets compression
policy and explicitly recompresses written extents; setting an inode flag alone
would not compress existing bytes. Unsupported/read-only filesystems and failed
compression fall back to the verified cache. The sibling CLI is never touched.
Replacement preserves ownership, permissions, and extended security attributes.
An already matching inherited security label is left alone; failure to preserve
a differing label disables replacement. Compression-specific resource metadata
is regenerated for the raw image instead of copied from the carrier.
On macOS, a carrier with an ACL not equivalent to its mode bits uses the verified
cache instead, because staging replacement cannot safely preserve that ACL.

Windows never replaces a loaded carrier DLL. New persistent and process-local
cache images are ordinary, uncompressed files: first loading an NTFS-compressed
DLL adds substantial startup latency. Before decoding, the loader clears any
compression inherited from the cache directory through the private staging
file's existing write handle. Ordinary files require no compression control call,
and the user's directory policy remains unchanged. Failure to prepare the image
uses the usual cache error/fallback path. Full-byte verification still precedes
publication and loading. Existing compressed cache entries remain immutable and
are fully verified on every hit; corrupt entries are replaced by new ordinary
images. The npm carrier's zstd payload is unchanged.

## Verification

```sh
git submodule update --init --recursive
cargo test -p swc_native_addon -p swc_native_addon_pack -p binding_native_addon
python3 crates/swc_native_addon/scripts/msrv.py
cargo fmt --all
cargo clippy --all --all-targets -- -D warnings
```

The MSRV script copies only these private components into a temporary workspace
and uses Rust 1.85 with the existing dependency versions. SWC's main workspace
uses a v4 lockfile and nightly flags, so those settings cannot directly serve as
the MSRV harness. The script leaves the repository lockfile and configuration
unchanged. Fixtures are compiled from Rust source and stripped during testing;
they are real native libraries, not byte arrays pretending to be addons.

Run the carrier smoke suite using each package minimum, for example:

```sh
SWC_TEST_NODE=/absolute/node-10.0.0/bin/node \
  cargo test -p binding_native_addon --test carrier
```

On matching hosts, explicitly run the filesystem tests:

```sh
SWC_TEST_VOLUME=/writable/apfs \
  cargo test -p swc_native_addon --test platform apfs_self_replacement -- --ignored --exact
SWC_TEST_VOLUME=/writable/btrfs \
  cargo test -p swc_native_addon --test platform btrfs_self_replacement -- --ignored --exact
cargo test -p swc_native_addon --test platform ntfs_compression -- --ignored --exact
cargo test -p swc_native_addon --test ntfs -- --ignored
```

Cross-target `cargo check` validates Rust adapters but cannot establish native
loading, signing, filesystem compression, or Windows deletion semantics. Report
those tests as unavailable, with the actual host/tool/filesystem reason, whenever
they cannot run. This implementation was written afresh; no PR #12000 or
MIT-licensed PoC implementation was copied.
The original Node.js registration-interface attribution is retained in
`bindings/binding_native_addon/NOTICE` and must accompany distributed carriers.

See [VERIFICATION.md](VERIFICATION.md) for the implementation run's results and
the native platform checks that still require matching hosts.
