/* SPDX-License-Identifier: GPL-2.0-or-later */
/** @file Exercise the dynamic v1 entry point and the two installed providers. */
#include <rptadvmedia/rptadvmedia.h>
#include <string.h>

static int compatible(const struct rptadv_media_descriptor *api)
{
    return api && api->struct_size >= sizeof(*api) &&
           api->abi_version == RPTADV_MEDIA_PREPARER_ABI_VERSION &&
           !memcmp(api->capability, "rptadv.media\0\0\0", sizeof(api->capability)) &&
           api->create && api->destroy && api->open_file && api->open_speech &&
           api->step_stream && api->close_stream;
}

static uint32_t cancelled(const void *context)
{
    return context == NULL;
}

int main(void)
{
    const struct rptadv_media_descriptor *api = rptadv_media_descriptor_v1();
    if (!compatible(api)) {
        return 1;
    }
    struct rptadv_media_descriptor wrong = *api;
    ++wrong.abi_version;
    if (compatible(&wrong)) {
        return 2;
    }
    const struct rptadv_file_descriptor *file = rptadv_file_adapter_descriptor();
    const struct rptadv_speech_descriptor *speech = rptadv_speech_adapter_descriptor();
    const uint8_t decoder[] = "ffmpeg", worker[] = "speech";
    const struct rptadv_media_programs programs = {
        sizeof(programs), 30000, decoder, sizeof(decoder) - 1, worker, sizeof(worker) - 1, NULL, NULL,
    };
    void *owner = NULL, *stream = NULL;
    if (api->create(file, NULL, &programs, &owner) != RPTADV_MEDIA_INCOMPATIBLE_ADAPTER || owner) {
        return 3;
    }
    if (api->create(file, speech, &programs, &owner) || !owner) {
        return 4;
    }
    const struct rptadv_media_cancellation cancel = {NULL, cancelled};
    const struct rptadv_media_speech_request request = {"Test", "unused", 100, 0};
    int ok = api->open_file(owner, "unused", &cancel, &stream) == RPTADV_MEDIA_CANCELLED &&
             !stream && api->open_speech(owner, &request, &cancel, &stream) == RPTADV_MEDIA_CANCELLED &&
             !stream;
    api->close_stream(stream);
    api->destroy(owner);
    return ok ? 0 : 5;
}
