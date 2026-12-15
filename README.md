# Media preparation

`librptadvmedia1` validates an installed pair of file and speech providers,
owns their contexts and checks source-rate PCM events. This is the initial
preparation boundary from [Product at 5751f384](https://github.com/cpeter1207/rpt_advanced/blob/5751f384/rust/product/src/media.rs).
The existing providers own decoding and synthesis. Product still selects
the providers, supervises work, converts source audio through the shared
ring, caches speech and admits prepared playback.

## Using the library

Install `librptadvmedia-dev` and use `pkg-config --cflags --libs rptadvmedia`.
The development package depends on the published ABI 3 file and speech
headers. The consumer must retain its chosen provider libraries for the
lifetime of every open context and stream.

1. Obtain `rptadv_media_descriptor_v1()`. Verify size, ABI version 1, the
   NUL-padded `rptadv.media` capability and all six functions.
2. Call `create` with both provider tables and literal executable path
   bytes. Supply both host reaper callbacks or neither. The first context
   is released if the second fails. A provider mismatch returns -8.
3. Call `open_file` or `open_speech` on a lifecycle worker. Keep the
   cancellation callback available during each synchronous call.
4. Call `step_stream` with a nonempty PCM buffer. Only a successful samples
   event makes that prefix readable. The stream reports format before
   samples and accepts finite normalized mono audio at 8–192 kHz.
   Pending carries no audio. A valid end follows at least one sample.
5. Close every returned stream once, including on cancellation or error.
   Stop new opens before destroying the owner. A live stream retains its
   own provider context until closed. Keep these calls off audio callbacks.

The [header](include/rptadvmedia/rptadvmedia.h) defines the ABI. The
[C smoke test](tests/descriptor_smoke.c) links the two installed adapters.
[Quality checks](QUALITY.md) cover the original provider admission,
rollback, file decoding, stream and error cases.
