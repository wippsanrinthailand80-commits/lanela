/*
 * lanela.h - C/C++ header for the lanela engine C ABI.
 *
 * The engine itself is written in Rust; this header lets C++ applications
 * drive the software renderer, run a game loop, load `.lnl` scenes and
 * synthesize audio without knowing Rust.
 */

#ifndef LANELA_H
#define LANELA_H

#ifdef __cplusplus
extern "C" {
#endif

typedef struct lanela_framebuffer lanela_framebuffer;
typedef struct lanela_game lanela_game;
typedef struct lanela_scene lanela_scene;

/* ---- Engine ---------------------------------------------------------- */
const char* lanela_version(void);

/* Rendering features bitmask: 1 software ray tracing, 2 FSR1-style
 * software upscaling, 4 DLSS available, 8 hardware ray tracing,
 * 16 FSR2 GPU. The software renderer has no GPU backend, so vendor
 * GPU features (4/8/16) report 0 and requests fall back gracefully. */
unsigned int lanela_render_features(void);
/* Upsample src into dst. mode: 0 nearest, 1 bilinear, 2 FSR, 3 DLSS
 * (falls back to FSR where DLSS is unavailable). Returns 1 on success. */
int lanela_fb_upscale(lanela_framebuffer* src, lanela_framebuffer* dst, int mode);

/* ---- Framebuffer lifecycle ------------------------------------------- */
lanela_framebuffer* lanela_fb_create(unsigned int width, unsigned int height);
void                lanela_fb_destroy(lanela_framebuffer* fb);
unsigned int        lanela_fb_width(lanela_framebuffer* fb);
unsigned int        lanela_fb_height(lanela_framebuffer* fb);

/* ---- Drawing (colors are floats in [0,1]) ---------------------------- */
void lanela_fb_clear(lanela_framebuffer* fb, float r, float g, float b, float a);
void lanela_fb_set_pixel(lanela_framebuffer* fb, unsigned int x, unsigned int y,
                         float r, float g, float b, float a);
int  lanela_fb_get_pixel(lanela_framebuffer* fb, unsigned int x, unsigned int y,
                         unsigned char out_rgba[4]);
void lanela_fb_rect(lanela_framebuffer* fb, unsigned int x, unsigned int y,
                    unsigned int w, unsigned int h, float r, float g, float b, float a);
void lanela_fb_line(lanela_framebuffer* fb, float x0, float y0, float x1, float y1,
                    float r, float g, float b, float a);
void lanela_fb_circle(lanela_framebuffer* fb, int cx, int cy, int radius,
                      float r, float g, float b, float a);

/* ---- Output ---------------------------------------------------------- */
int  lanela_fb_export_png(lanela_framebuffer* fb, const char* path);
void lanela_fb_ascii(lanela_framebuffer* fb, unsigned int cols, unsigned int rows);

/* ---- Game loop ------------------------------------------------------- */
typedef struct lanela_game_config {
    unsigned int width;
    unsigned int height;
    const char*  title;      /* NUL-terminated, may be NULL */
    float        fixed_dt;   /* seconds; <= 0 uses 1/60 */
} lanela_game_config;

typedef struct lanela_game_callbacks {
    void (*init)(void* user_data);
    void (*update)(void* user_data, float dt, float time);
    void (*render)(void* user_data, lanela_framebuffer* fb, float dt);
    void (*resize)(void* user_data, unsigned int width, unsigned int height);
    void* user_data;
} lanela_game_callbacks;

/* Creates a game runner. Returns NULL on failure. */
lanela_game* lanela_game_create(const lanela_game_config* config,
                                const lanela_game_callbacks* callbacks);
void         lanela_game_destroy(lanela_game* game);

/* Runs the loop: max_frames frames, or until quit when max_frames == 0. */
void         lanela_game_run(lanela_game* game, unsigned long long max_frames);
/* Sets internal render scale + upscaler (mode 0 off, 1 bilinear, 2 FSR,
 * 3 DLSS-with-fallback; scale in (0,1], 1.0 = native). */
void         lanela_game_set_upscale(lanela_game* game, int mode, float scale);
void         lanela_game_quit(lanela_game* game);

/* The runner's framebuffer (valid while the game handle is alive). */
lanela_framebuffer* lanela_game_fb(lanela_game* game);
float        lanela_game_time(lanela_game* game);

/* Audio: waveform 0 sine, 1 square, 2 triangle, 3 saw, 4 noise. */
int          lanela_game_play_tone(lanela_game* game, unsigned int waveform,
                                   float frequency, float duration, float volume);
/* Mix the next `frames` samples into `out`. Call from the render callback to
 * capture this frame's audio. Returns the number of samples written. */
unsigned int lanela_game_render_audio(lanela_game* game, float* out, unsigned int frames);
/* Render all remaining scheduled voices to a mono 16-bit WAV file. */
int          lanela_game_export_wav(lanela_game* game, const char* path);

/* ---- Scenes (.lnl) --------------------------------------------------- */
lanela_scene* lanela_scene_load_text(const char* src);
lanela_scene* lanela_scene_load_file(const char* path);
void          lanela_scene_destroy(lanela_scene* scene);

const char*   lanela_scene_name(lanela_scene* scene);
unsigned int  lanela_scene_object_count(lanela_scene* scene);
const char*   lanela_scene_object_name(lanela_scene* scene, unsigned int index);
/* Returns the object index, or -1 if no object has that name. */
int           lanela_scene_find(lanela_scene* scene, const char* name);

/* Each writes 3 floats to `out` and returns 1 on success, 0 on failure. */
int           lanela_scene_object_position(lanela_scene* scene, unsigned int index, float out_xyz[3]);
int           lanela_scene_object_rotation(lanela_scene* scene, unsigned int index, float out_xyz[3]);
int           lanela_scene_object_scale(lanela_scene* scene, unsigned int index, float out_xyz[3]);
/* Writes RGB floats; returns 1 if the object defines a color. */
int           lanela_scene_object_color(lanela_scene* scene, unsigned int index, float out_rgb[3]);
/* Writes RGBA floats; returns 1 if the object defines a color. */
int           lanela_scene_object_color_rgba(lanela_scene* scene, unsigned int index, float out_rgba[4]);

/* Distinguish "no sprite/mesh/material" from id 0. Returns 1/0. */
int           lanela_scene_object_has_sprite(lanela_scene* scene, unsigned int index);
int           lanela_scene_object_has_mesh(lanela_scene* scene, unsigned int index);
int           lanela_scene_object_has_material(lanela_scene* scene, unsigned int index);

/* Serializes the scene back to .lnl text (snprintf-style): writes text+NUL
 * into out when it fits in capacity, and returns the length needed
 * excluding the NUL. Pass NULL/0 to only query the length. */
unsigned int  lanela_scene_write_text(lanela_scene* scene, char* out, unsigned int capacity);
/* Writes the scene to a .lnl file at path. Returns 1 on success. */
int           lanela_scene_save_file(lanela_scene* scene, const char* path);

/* Returns 0 when the object has no sprite / mesh / material. */
unsigned long long lanela_scene_object_sprite(lanela_scene* scene, unsigned int index);
unsigned long long lanela_scene_object_mesh(lanela_scene* scene, unsigned int index);
unsigned long long lanela_scene_object_material(lanela_scene* scene, unsigned int index);
int           lanela_scene_object_visible(lanela_scene* scene, unsigned int index);
unsigned int  lanela_scene_object_tag_count(lanela_scene* scene, unsigned int index);
const char*   lanela_scene_object_tag(lanela_scene* scene, unsigned int index, unsigned int tag_index);

/* ---- Audio synthesis ------------------------------------------------- */
/* Renders a single synthesized tone to a mono 16-bit WAV file. */
int lanela_audio_tone_wav(unsigned int waveform, float frequency, float duration,
                          float volume, unsigned int sample_rate, const char* path);
/* Writes raw mono float samples (in [-1, 1]) to a 16-bit WAV file. */
int lanela_audio_write_wav(const float* samples, unsigned int count,
                           unsigned int sample_rate, const char* path);

#ifdef __cplusplus
}

#include <cstddef>
#include <string>

/* Optional RAII wrapper for framebuffers. */
class LanelaFramebuffer {
public:
    LanelaFramebuffer(unsigned int width, unsigned int height)
        : fb_(lanela_fb_create(width, height)) {}

    ~LanelaFramebuffer() { lanela_fb_destroy(fb_); }

    LanelaFramebuffer(const LanelaFramebuffer&) = delete;
    LanelaFramebuffer& operator=(const LanelaFramebuffer&) = delete;

    void clear(float r, float g, float b, float a = 1.0f) {
        lanela_fb_clear(fb_, r, g, b, a);
    }

    void rect(unsigned int x, unsigned int y, unsigned int w, unsigned int h,
              float r, float g, float b, float a = 1.0f) {
        lanela_fb_rect(fb_, x, y, w, h, r, g, b, a);
    }

    void circle(int cx, int cy, int radius,
                float r, float g, float b, float a = 1.0f) {
        lanela_fb_circle(fb_, cx, cy, radius, r, g, b, a);
    }

    void line(float x0, float y0, float x1, float y1,
              float r, float g, float b, float a = 1.0f) {
        lanela_fb_line(fb_, x0, y0, x1, y1, r, g, b, a);
    }

    bool save(const char* path) const {
        return lanela_fb_export_png(fb_, path) != 0;
    }

    void ascii(unsigned int cols = 80, unsigned int rows = 30) const {
        lanela_fb_ascii(fb_, cols, rows);
    }

    lanela_framebuffer* raw() const { return fb_; }

private:
    lanela_framebuffer* fb_;
};

/* Optional RAII wrapper for loaded scenes. */
class LanelaScene {
public:
    explicit LanelaScene(const char* path) : scene_(lanela_scene_load_file(path)) {}

    static LanelaScene from_text(const char* src) {
        LanelaScene s;
        lanela_scene_destroy(s.scene_);
        s.scene_ = lanela_scene_load_text(src);
        return s;
    }

    ~LanelaScene() { lanela_scene_destroy(scene_); }

    LanelaScene(const LanelaScene&) = delete;
    LanelaScene& operator=(const LanelaScene&) = delete;
    LanelaScene(LanelaScene&& other) noexcept : scene_(other.scene_) { other.scene_ = nullptr; }
    LanelaScene& operator=(LanelaScene&& other) noexcept {
        if (this != &other) {
            lanela_scene_destroy(scene_);
            scene_ = other.scene_;
            other.scene_ = nullptr;
        }
        return *this;
    }

    bool valid() const { return scene_ != nullptr; }
    const char* name() const { return valid() ? lanela_scene_name(scene_) : ""; }
    unsigned int count() const { return valid() ? lanela_scene_object_count(scene_) : 0; }
    const char* object_name(unsigned int i) const { return lanela_scene_object_name(scene_, i); }
    int find(const char* name) const { return lanela_scene_find(scene_, name); }
    bool position(unsigned int i, float out[3]) const {
        return lanela_scene_object_position(scene_, i, out) != 0;
    }
    bool rotation(unsigned int i, float out[3]) const {
        return lanela_scene_object_rotation(scene_, i, out) != 0;
    }
    bool scale(unsigned int i, float out[3]) const {
        return lanela_scene_object_scale(scene_, i, out) != 0;
    }
    bool color(unsigned int i, float out[3]) const {
        return lanela_scene_object_color(scene_, i, out) != 0;
    }
    bool color_rgba(unsigned int i, float out[4]) const {
        return lanela_scene_object_color_rgba(scene_, i, out) != 0;
    }
    unsigned long long sprite(unsigned int i) const { return lanela_scene_object_sprite(scene_, i); }
    unsigned long long mesh(unsigned int i) const { return lanela_scene_object_mesh(scene_, i); }
    unsigned long long material(unsigned int i) const { return lanela_scene_object_material(scene_, i); }
    bool has_sprite(unsigned int i) const { return lanela_scene_object_has_sprite(scene_, i) != 0; }
    bool has_mesh(unsigned int i) const { return lanela_scene_object_has_mesh(scene_, i) != 0; }
    bool has_material(unsigned int i) const { return lanela_scene_object_has_material(scene_, i) != 0; }
    bool visible(unsigned int i) const { return lanela_scene_object_visible(scene_, i) != 0; }
    unsigned int tag_count(unsigned int i) const { return lanela_scene_object_tag_count(scene_, i); }
    const char* tag(unsigned int i, unsigned int j) const { return lanela_scene_object_tag(scene_, i, j); }
    /* Serializes the scene back to .lnl text. */
    std::string to_text() const {
        unsigned int needed = lanela_scene_write_text(scene_, nullptr, 0);
        std::string buf(needed + 1, '\0');
        lanela_scene_write_text(scene_, buf.data(), static_cast<unsigned int>(buf.size()));
        buf.resize(needed);
        return buf;
    }
    bool save(const char* path) const { return lanela_scene_save_file(scene_, path) != 0; }

    lanela_scene* raw() const { return scene_; }

private:
    LanelaScene() : scene_(nullptr) {}
    lanela_scene* scene_;
};
#endif /* __cplusplus */

#endif /* LANELA_H */
