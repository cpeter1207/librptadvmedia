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
