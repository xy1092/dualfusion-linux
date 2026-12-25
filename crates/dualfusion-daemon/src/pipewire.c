#define _GNU_SOURCE
/* Thin native PipeWire/SPA adapter. No allocation, blocking calls or logging
 * in process(). All graph changes run on the PipeWire main loop. */
#include <pipewire/pipewire.h>
#include <pipewire/extensions/metadata.h>
#include <spa/param/audio/format-utils.h>
#include <spa/param/props.h>
#include <spa/utils/json.h>
#include <stdatomic.h>

extern uint32_t df_settings(const void *, char *, size_t, uint64_t *);
extern void df_mic_reply(const void *, uint64_t, int);
extern void df_sink_volume(const void *, float);
extern void df_notify(const void *, uint32_t, bool);
extern void df_process(const void *, uint32_t, int16_t *, size_t);

enum { SINK, MIC, TAP, USB, N_STREAMS };
enum { CAPTURE = 1, WIRED = 2, MUTED = 4, QUIT = 8, SET_MUTE = 16, WIRELESS = 32, ALLOW_MIC = 64 };
struct bridge;
struct stream {
    struct bridge *owner;
    struct pw_stream *pw;
    struct spa_hook hook;
    unsigned kind, channels;
    atomic_uint format;
};
struct node {
    struct spa_list link;
    struct bridge *owner;
    struct pw_node *pw;
    struct spa_hook hook;
    uint32_t id;
    char name[512];
    bool mic, usb, four_channels, unity_set, known, muted, source;
    float volume;
};
struct bridge {
    const void *ctx;
    struct pw_main_loop *loop;
    struct pw_core *core;
    struct pw_registry *registry;
    struct pw_metadata *metadata;
    struct spa_hook core_hook, registry_hook, metadata_hook;
    struct spa_list nodes;
    struct stream streams[N_STREAMS];
    uint32_t flags, metadata_id, usb_id;
    char target[512], default_mic[512], default_sink[512];
    uint64_t request;
    uint32_t pending_node;
    bool desired;
};

static void process(void *data) {
    struct stream *s = data;
    struct pw_buffer *pb = pw_stream_dequeue_buffer(s->pw);
    if (!pb) return;
    struct spa_buffer *b = pb->buffer;
    if (!b->n_datas) goto done;
    struct spa_data *d = &b->datas[0];
    const unsigned fmt = atomic_load(&s->format);
    if (!d->data || !d->chunk || !fmt) goto done;
    const bool output = s->kind == MIC || s->kind == USB;
    const bool f32 = fmt == SPA_AUDIO_FORMAT_F32;
    const size_t stride = s->channels * (f32 ? sizeof(float) : sizeof(int16_t));
    const size_t offset = output ? 0 : SPA_MIN(d->chunk->offset, d->maxsize);
    size_t frames = (d->maxsize - offset) / stride;
    if (output) {
        frames = SPA_MIN(frames, pb->requested ? pb->requested : 512);
        d->chunk->offset = 0;
        d->chunk->size = frames * stride;
        d->chunk->stride = stride;
        d->chunk->flags = 0;
        pb->size = frames;
    } else {
        frames = SPA_MIN(frames, d->chunk->size / stride);
    }
    uint8_t *ptr = (uint8_t *)d->data + offset;
    while (frames) {
        int16_t pcm[256 * 4];
        const size_t n = SPA_MIN(frames, (size_t)256);
        const size_t samples = n * s->channels;
        if (output || (d->chunk->flags & SPA_CHUNK_FLAG_EMPTY)) {
            memset(pcm, 0, samples * sizeof(int16_t));
        } else if (f32) {
            for (size_t i = 0; i < samples; i++) {
                float x;
                memcpy(&x, ptr + i * sizeof(x), sizeof(x));
                pcm[i] = x != x ? 0 : x >= 1 ? 32767 : x <= -1 ? -32768 : (int16_t)(x * 32768.f);
            }
        } else {
            memcpy(pcm, ptr, samples * sizeof(int16_t));
        }
        df_process(s->owner->ctx, s->kind, pcm, n);
        if (output && f32) {
            for (size_t i = 0; i < samples; i++) {
                float x = pcm[i] / 32768.f;
                memcpy(ptr + i * sizeof(x), &x, sizeof(x));
            }
        } else if (output) {
            memcpy(ptr, pcm, samples * sizeof(int16_t));
        }
        ptr += n * stride;
        frames -= n;
    }
done:
    pw_stream_queue_buffer(s->pw, pb);
}

static void format_changed(void *data, uint32_t id, const struct spa_pod *param) {
    if (id != SPA_PARAM_Format) return;
    struct stream *s = data;
    struct spa_audio_info_raw raw = {0};
    if (param && spa_format_audio_raw_parse(param, &raw) >= 0 &&
        raw.channels == s->channels && raw.rate == 48000 &&
        (raw.format == SPA_AUDIO_FORMAT_S16 || raw.format == SPA_AUDIO_FORMAT_F32))
        atomic_store(&s->format, raw.format);
    else
        atomic_store(&s->format, 0);
}

static void state_changed(void *data, enum pw_stream_state old,
                          enum pw_stream_state state, const char *error) {
    struct stream *s = data;
    (void)old;
    if (s->kind == MIC) df_notify(s->owner->ctx, 1, state == PW_STREAM_STATE_STREAMING);
    if (s->kind == USB) df_notify(s->owner->ctx, 3, state == PW_STREAM_STATE_STREAMING);
    if (state == PW_STREAM_STATE_ERROR)
        fprintf(stderr, "PipeWire stream %u: %s\n", s->kind, error ? error : "error");
}
static const struct pw_stream_events stream_events = {
    PW_VERSION_STREAM_EVENTS, .state_changed = state_changed, .param_changed = format_changed, .process = process,
};

static void close_stream(struct stream *s) {
    if (!s->pw) return;
    spa_hook_remove(&s->hook);
    pw_stream_destroy(s->pw);
    s->pw = NULL;
    if (s->kind == MIC) df_notify(s->owner->ctx, 1, false);
    if (s->kind == USB) df_notify(s->owner->ctx, 3, false);
}

static void configure_stream(struct bridge *b, unsigned kind, bool enabled, const char *target) {
    static const char *names[] = {"dualfusion.sink","dualfusion.mic","dualfusion.monitor","dualfusion.usb"};
    static const char *titles[] = {"DualSense Wireless (4ch Haptics + Audio)","DualSense Wireless Mic",
                                   "DualFusion Audio to Haptics","DualFusion USB Rear Haptics"};
    static const char *classes[] = {"Audio/Sink","Audio/Source","Stream/Input/Audio","Stream/Output/Audio"};
    struct stream *s = &b->streams[kind];
    if (!enabled) { close_stream(s); return; }
    if (s->pw) return;
    s->owner = b;
    s->kind = kind;
    s->channels = kind == MIC ? 1 : kind == TAP ? 2 : 4;
    atomic_init(&s->format, 0);
    struct pw_properties *props = pw_properties_new(
        PW_KEY_NODE_NAME, names[kind], PW_KEY_NODE_DESCRIPTION, titles[kind],
        PW_KEY_MEDIA_TYPE, "Audio", PW_KEY_MEDIA_CLASS, classes[kind],
        PW_KEY_MEDIA_CATEGORY, kind == MIC || kind == TAP ? "Capture" : "Playback",
        PW_KEY_NODE_VIRTUAL, "true", PW_KEY_NODE_LATENCY, "512/48000",
        "audio.position", kind == MIC ? "MONO" : kind == TAP ? "FL,FR" : "FL,FR,RL,RR",
        "priority.session", "1", NULL);
    enum pw_stream_flags flags = PW_STREAM_FLAG_MAP_BUFFERS | PW_STREAM_FLAG_RT_PROCESS;
    if (kind == TAP) {
        pw_properties_set(props, PW_KEY_STREAM_CAPTURE_SINK, "true");
        pw_properties_set(props, PW_KEY_NODE_PASSIVE, "true");
        flags |= PW_STREAM_FLAG_AUTOCONNECT;
    } else if (kind == USB) {
        /* Never let a haptics-only playback stream fall back to the desktop speakers. */
        pw_properties_set(props, PW_KEY_TARGET_OBJECT, target);
        pw_properties_set(props, "node.dont-fallback", "true");
        pw_properties_set(props, "stream.dont-remix", "true");
        flags |= PW_STREAM_FLAG_AUTOCONNECT | PW_STREAM_FLAG_DONT_RECONNECT;
    }
    s->pw = pw_stream_new(b->core, titles[kind], props);
    if (!s->pw) return;
    pw_stream_add_listener(s->pw, &s->hook, &stream_events, s);
    uint8_t buffer[1024];
    struct spa_pod_builder builder = SPA_POD_BUILDER_INIT(buffer, sizeof(buffer));
    struct spa_audio_info_raw raw = { .rate = 48000, .channels = s->channels,
        .position = {SPA_AUDIO_CHANNEL_FL, SPA_AUDIO_CHANNEL_FR, SPA_AUDIO_CHANNEL_RL, SPA_AUDIO_CHANNEL_RR} };
    if (kind == MIC) raw.position[0] = SPA_AUDIO_CHANNEL_MONO;
    const struct spa_pod *formats[2];
    raw.format = SPA_AUDIO_FORMAT_S16;
    formats[0] = spa_format_audio_raw_build(&builder, SPA_PARAM_EnumFormat, &raw);
    raw.format = SPA_AUDIO_FORMAT_F32;
    formats[1] = spa_format_audio_raw_build(&builder, SPA_PARAM_EnumFormat, &raw);
    enum pw_direction dir = kind == MIC || kind == USB ? PW_DIRECTION_OUTPUT : PW_DIRECTION_INPUT;
    if (pw_stream_connect(s->pw, dir, PW_ID_ANY, flags, formats, 2) < 0) close_stream(s);
}

static bool selected(const struct node *n) {
    const struct bridge *b = n->owner;
    if (!n->source) return false;
    if (!strcmp(b->target,"@default")) return !strcmp(n->name,b->default_mic);
    if (!strcmp(b->target,"@controller"))
        return b->flags & WIRELESS ? !strcmp(n->name,"dualfusion.mic") : (b->flags & WIRED) && n->mic;
    return !strcmp(n->name,b->target);
}
static void reply(struct bridge *b, int value) {
    if (b->request) df_mic_reply(b->ctx, b->request, value);
    b->request = 0;
    b->pending_node = PW_ID_ANY;
}

static void sync_target(struct bridge *b) {
    struct node *n, *match = NULL;
    bool write = b->flags & SET_MUTE;
    b->flags &= ~SET_MUTE;
    spa_list_for_each(n, &b->nodes, link) {
        if (!selected(n)) continue;
        if (match) { reply(b, -1); return; }
        match = n;
    }
    if (!match || !match->known) { reply(b, -1); return; }
    n = match;
    bool desired = b->flags & MUTED;
    if (!write || n->muted == desired) {
        if (b->pending_node != PW_ID_ANY && n->id == b->pending_node && n->muted != b->desired) return;
        df_notify(b->ctx, 2, n->muted);
        reply(b, n->muted);
        return;
    }

    uint8_t buffer[256];
    struct spa_pod_builder build = SPA_POD_BUILDER_INIT(buffer, sizeof(buffer));
    const struct spa_pod *props = spa_pod_builder_add_object(&build,
        SPA_TYPE_OBJECT_Props, SPA_PARAM_Props, SPA_PROP_mute, SPA_POD_Bool(desired));
    struct pw_stream *local = b->streams[MIC].pw;
    int rc;
    b->desired = desired;
    b->pending_node = n->id;
    if (local && n->id == pw_stream_get_node_id(local)) {
#if PW_CHECK_VERSION(1, 2, 0)
        rc = pw_stream_set_param(local, SPA_PARAM_Props, props);
#else
        float value = desired ? 1.f : 0.f;
        rc = pw_stream_set_control(local, SPA_PROP_mute, 1, &value, 0);
#endif
    } else {
        rc = pw_node_set_param(n->pw, SPA_PARAM_Props, 0, props);
    }
    if (rc < 0) reply(b, -1);
}

static void sync_volume(struct bridge *b) {
    struct node *n;
    spa_list_for_each(n, &b->nodes, link) {
        if (!strcmp(n->name, b->default_sink)) {
            df_sink_volume(b->ctx, n->volume);
            return;
        }
    }
    df_sink_volume(b->ctx, -1.f);
}

/* The selected USB sink can appear before the HID device or vice versa.
 * Set gain once per node, not on subsequent mixer notifications. */
static void usb_unity(struct node *n) {
    if (n->unity_set || !n->four_channels || n->owner->usb_id != n->id) return;
    float volumes[4] = {1.f, 1.f, 1.f, 1.f};
    uint8_t buffer[256];
    struct spa_pod_builder build = SPA_POD_BUILDER_INIT(buffer, sizeof(buffer));
    const struct spa_pod *props = spa_pod_builder_add_object(&build,
        SPA_TYPE_OBJECT_Props, SPA_PARAM_Props,
        SPA_PROP_mute, SPA_POD_Bool(false),
        SPA_PROP_channelVolumes, SPA_POD_Array(sizeof(float), SPA_TYPE_Float, 4, volumes));
    n->unity_set = true;
    pw_node_set_param(n->pw, SPA_PARAM_Props, 0, props);
}

static void props_changed(void *data, int seq, uint32_t id, uint32_t index,
                          uint32_t next, const struct spa_pod *param) {
    (void)seq; (void)index; (void)next;
    struct node *n = data;
    if (id != SPA_PARAM_Props || !param) return;
    const struct spa_pod_prop *prop = spa_pod_find_prop(param, NULL, SPA_PROP_channelVolumes);
    float channels[SPA_AUDIO_MAX_CHANNELS];
    uint32_t count = prop ? spa_pod_copy_array(&prop->value, SPA_TYPE_Float, channels, SPA_AUDIO_MAX_CHANNELS) : 0;
    if (n->usb && count == 4) {
        n->four_channels = true;
        usb_unity(n);
    }
    if (count) {
        n->volume = channels[0];
        for (uint32_t i = 1; i < count; ++i) n->volume = SPA_MAX(n->volume, channels[i]);
    } else if ((prop = spa_pod_find_prop(param, NULL, SPA_PROP_volume))) {
        spa_pod_get_float(&prop->value, &n->volume);
    }
    if (!strcmp(n->name, n->owner->default_sink)) sync_volume(n->owner);
    prop = spa_pod_find_prop(param, NULL, SPA_PROP_mute);
    if (!prop || spa_pod_get_bool(&prop->value, &n->muted) < 0) return;
    n->known = true;
    if (selected(n)) sync_target(n->owner);
}
static const struct pw_node_events node_events = {PW_VERSION_NODE_EVENTS, .param = props_changed};

static void find_json_str(const char *value, const char *want, char *out, size_t cap) {
    struct spa_json it[2];
    const char *v;
    char k[64];
    int len;
    if (!value || !cap) return;
    spa_json_init(&it[0], value, strlen(value));
    if (spa_json_enter_object(&it[0], &it[1]) <= 0) return;
    while ((len = spa_json_get_string(&it[1], k, sizeof(k))) > 0) {
        if ((len = spa_json_next(&it[1], &v)) <= 0) break;
        if (!strcmp(k, want)) {
            spa_json_parse_stringn(v, len, out, cap);
            return;
        }
    }
}

static int metadata_changed(void *data, uint32_t subject, const char *key, const char *type, const char *value) {
    struct bridge *b = data;
    (void)type;
    if (subject != PW_ID_CORE || !key) return 0;
    if (!strcmp(key, "default.audio.sink")) {
        b->default_sink[0] = 0;
        find_json_str(value, "name", b->default_sink, sizeof(b->default_sink));
        sync_volume(b);
        return 0;
    }
    if (strcmp(key, "default.audio.source")) return 0;
    b->default_mic[0] = 0;
    find_json_str(value, "name", b->default_mic, sizeof(b->default_mic));
    sync_target(b);
    return 0;
}
static const struct pw_metadata_events meta_events = {PW_VERSION_METADATA_EVENTS,.property = metadata_changed};

static void streams(struct bridge *b) {
    configure_stream(b, SINK, b->flags & WIRELESS, NULL);
    configure_stream(b, MIC, (b->flags & WIRELESS) && (b->flags & ALLOW_MIC), NULL);
    configure_stream(b, TAP, (b->flags & CAPTURE) && (b->flags & (WIRELESS | WIRED)), NULL);
    struct node *n;
    if (b->flags & WIRED) {
        spa_list_for_each(n, &b->nodes, link) {
            if (n->usb) {
                if (b->usb_id != n->id) close_stream(&b->streams[USB]);
                b->usb_id = n->id;
                usb_unity(n);
                configure_stream(b, USB, true, n->name);
                return;
            }
        }
    }
    b->usb_id = PW_ID_ANY;
    close_stream(&b->streams[USB]);
}
static void settings(void *data, int fd, uint32_t mask) {
    struct bridge *b = data;
    (void)fd; (void)mask;
    char target[sizeof(b->target)];
    uint64_t serial;
    uint32_t flags = df_settings(b->ctx, target, sizeof(target), &serial);
    if (flags & QUIT) { b->flags = flags; pw_main_loop_quit(b->loop); return; }
    if (serial || strcmp(target, b->target)) {
        b->request = serial;
        b->pending_node = PW_ID_ANY;
    }
    snprintf(b->target, sizeof(b->target), "%s", target);
    b->flags = flags;
    streams(b);
    sync_target(b);
}
static void global(void *data, uint32_t id, uint32_t permissions, const char *type,
                   uint32_t version, const struct spa_dict *props) {
    struct bridge *b = data;
    (void)permissions;
    if (!props) return;
    if (!strcmp(type,PW_TYPE_INTERFACE_Metadata) && !b->metadata) {
        const char *key = spa_dict_lookup(props,"metadata.name");
        if (!key || strcmp(key,"default")) return;
        b->metadata = pw_registry_bind(b->registry,id,type,SPA_MIN(version,(uint32_t)PW_VERSION_METADATA),0);
        if (b->metadata) {
            b->metadata_id = id;
            pw_metadata_add_listener(b->metadata,&b->metadata_hook,&meta_events,b);
        }
        return;
    }
    if (strcmp(type,PW_TYPE_INTERFACE_Node)) return;
    const char *name = spa_dict_lookup(props,PW_KEY_NODE_NAME);
    const char *mc = spa_dict_lookup(props,PW_KEY_MEDIA_CLASS);
    if (!name || !mc || (!strstr(mc,"Audio") && !strstr(mc,"audio"))) return;
    struct node *n = calloc(1,sizeof(*n));
    if (!n) return;
    n->id = id;
    n->owner = b;
    n->volume = -1.f;
    n->source = !strcmp(mc, "Audio/Source") || !strcmp(mc,"Stream/Input/Audio");
    snprintf(n->name,sizeof(n->name),"%s",name);
    bool sony = strcasestr(name,"DualSense") || (strcasestr(name,"Sony") && strcasestr(name,"Wireless_Controller"));
    n->mic = sony && !strcmp(mc,"Audio/Source");
    const char *override = getenv("DUALFUSION_USB_SINK");
    n->usb = !strcmp(mc,"Audio/Sink") && strcmp(name,"dualfusion.sink") &&
        (override ? !strcmp(name,override) : sony && !strncmp(name,"alsa_output.usb-",16));
    n->pw = pw_registry_bind(b->registry,id,type,SPA_MIN(version,(uint32_t)PW_VERSION_NODE),0);
    if (!n->pw) { free(n); return; }
    spa_list_append(&b->nodes,&n->link);
    pw_node_add_listener(n->pw,&n->hook,&node_events,n);
    uint32_t params[] = { SPA_PARAM_Props };
    pw_node_subscribe_params(n->pw,params,1);
    if (n->usb) streams(b);
    if (selected(n)) sync_target(b);
}
static void free_node(struct node *n) {
    spa_list_remove(&n->link);
    spa_hook_remove(&n->hook);
    pw_proxy_destroy((struct pw_proxy *)n->pw);
    free(n);
}
static void global_remove(void *data,uint32_t id) {
    struct bridge *b = data;
    if (b->metadata && id == b->metadata_id) {
        spa_hook_remove(&b->metadata_hook);
        pw_proxy_destroy((struct pw_proxy *)b->metadata);
        b->metadata = NULL;
        b->default_mic[0] = 0;
        b->default_sink[0] = 0;
        sync_volume(b);
    }
    struct node *n;
    spa_list_for_each(n,&b->nodes,link) {
        if (n->id == id) {
            if (id == b->pending_node) reply(b, -1);
            free_node(n);
            sync_volume(b);
            if (id == b->usb_id) streams(b);
            break;
        }
    }
}
static const struct pw_registry_events registry_events = {
    PW_VERSION_REGISTRY_EVENTS, .global = global, .global_remove = global_remove,
};
static void core_error(void *data,uint32_t id,int seq,int res,const char *message) {
    struct bridge *b = data;
    (void)seq; (void)message;
    if (id == PW_ID_CORE && res < 0) pw_main_loop_quit(b->loop);
}
static const struct pw_core_events core_events = {PW_VERSION_CORE_EVENTS,.error = core_error};

void df_pw_init(void) { pw_init(NULL,NULL); }
void df_pw_deinit(void) { pw_deinit(); }

int df_pw_run(const void *ctx,int wake) {
    struct bridge b = {.ctx = ctx, .usb_id = PW_ID_ANY, .pending_node = PW_ID_ANY};
    spa_list_init(&b.nodes);
    b.loop = pw_main_loop_new(NULL);
    if (!b.loop) return -ENOMEM;
    struct pw_loop *loop = pw_main_loop_get_loop(b.loop);
    struct pw_context *context = pw_context_new(loop,NULL,0);
    int rc = -ENOTCONN;
    if (!context) goto out;
    b.core = pw_context_connect(context,NULL,0);
    if (!b.core) goto out;
    pw_core_add_listener(b.core,&b.core_hook,&core_events,&b);
    b.registry = pw_core_get_registry(b.core,PW_VERSION_REGISTRY,0);
    if (!b.registry) goto out;
    pw_registry_add_listener(b.registry,&b.registry_hook,&registry_events,&b);
    struct spa_source *event = pw_loop_add_io(loop,wake,SPA_IO_IN,false,settings,&b);
    if (!event) goto out;
    df_notify(ctx,0,true);
    settings(&b,wake,0);
    if (!(b.flags & QUIT)) rc = pw_main_loop_run(b.loop);
    pw_loop_destroy_source(loop,event);
out:
    for (unsigned i=0;i<N_STREAMS;i++) close_stream(&b.streams[i]);
    struct node *n, *tmp;
    spa_list_for_each_safe(n,tmp,&b.nodes,link) free_node(n);
    if (b.metadata) pw_proxy_destroy((struct pw_proxy *)b.metadata);
    if (b.registry) pw_proxy_destroy((struct pw_proxy *)b.registry);
    if (b.core) pw_core_disconnect(b.core);
    if (context) pw_context_destroy(context);
    pw_main_loop_destroy(b.loop);
    return rc;
}
