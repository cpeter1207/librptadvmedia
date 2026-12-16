# Quality checks

`make quality` runs formatting, strict Clippy, C smoke-source analysis,
Doxygen, and warning-free Rustdoc. `make test` runs Rust and C ABI tests.
`make coverage` checks production Rust line and branch coverage on Debian 13
amd64. `make platform-verify` checks staged installation, Debian packages, and
the source archive on each native Debian 13 architecture.

The required GitHub pull request gate runs those checks through the shared
workflow. Run local targeted checks in the project-owned labeled container
using `tools/run-in-quality-container.sh` and a freshly pulled quality image.

## Provider requirements

Use the Debian 13 signed project archive. Install
`librptadv-file-adapter-dev` and `librptadv-speech-adapter-dev` at
0.1.0~alpha30-1 or newer, plus libclang-dev. The component quality
Dockerfile checks the archive primary fingerprint and uses one signed
index for the four development and runtime packages. Rust bindings
are generated from their installed public headers.

The transfer covers Product's NativeMediaPreparer::from_descriptors,
Context, ProviderStream, status mapping and source-rate checks.
The original tests for incompatible or incomplete tables, second-create
rollback, malformed provider output and retained speech stream lifetime
are in src/tests. The real WAV test verifies the same 2,205 source samples
at 22,050 Hz and the original host-reaper counters. The controller's
separate conversion check still expects 4,800 output samples at 48 kHz.

The C smoke test exercises both installed DSOs through the same public
v1 descriptor before installation, after staging, and in the built Debian
packages. Production accepts the caller's tables and has no static copy
of either adapter.

## Fluent contract

The source-owned image also installs the signed
`rpt-advanced-lang-en-us` package (`>= 1.0.0-1`, `<< 2~`) for tests. The
host using installed sources retains the runtime dependency. Neither the
runtime nor development library package owns a language file. Rust tests
include the external fixture only in test builds. An isolated build can
set `RPTADV_TEST_PACKAGE_DIR` to the absolute v1 directory from an extracted
package. Production always reads the standard versioned directory.

The transferred tests cover the full built-in contract, partial overlays,
typed values, duration bounds, invalid forms, generation retention, wording
replacement and rollback. The pattern and projection tests preserve native
reference validation, cycle checks, inherited argument scopes and fallback.
The separate C fixture links only the media library. The test, staged install,
Debian and distribution checks compile it against the corresponding headers
and render the supplied language pack without relying on its exact wording.
Staging checks the pkg-config version. The Debian check also compares the
packaged symbols file with the declared minimum versions for the original
media descriptor and the two new interfaces.

The projection table uses the same prepared catalog ownership contract. Its
ABI tests exercise current, inherited and installed fallback bindings, invalid
and duplicate inputs, per-attribute rejection, unavailable readings, ordered
composition callbacks, validation and generation retirement. The independent
C fixture also compiles and renders a fragment after releasing its pattern.

Controller warmup and sentence-boundary tests now live under `src/tests`.
Descriptor cases check long incoming text, duration joins, timeouts and
scheduled warnings against their respective byte limits. They also exercise
independent authored locales, empty binding scopes, retained inline patterns
and generation checks when comparing and warming fragments.
