// C++ example using the lanela C ABI: game loop, scene loading, audio.
//
// Build after building lanela-capi:
//   cargo build -p lanela-capi --release
//   clang++ -std=c++17 examples/cpp_game.cpp -Iinclude -Ltarget/release -llanela_capi \
//     -Wl,-rpath,target/release -o cpp_game
// Run from the repository root:
//   ./cpp_game

#include "lanela.h"
#include <cmath>
#include <cstdio>
#include <filesystem>
#include <system_error>
#include <vector>

struct MyGame {
    float time = 0.0f;
    int frames = 0;
    lanela_game* handle = nullptr;   // for pulling audio from callbacks
    LanelaScene* level = nullptr;
    std::vector<float> audio;        // recorded mix
    float gem_x = 240.0f;
    float gem_y = 296.0f;
    float gem_color[3] = {0.25f, 0.88f, 0.82f};
};

static void on_init(void* user) {
    MyGame* g = static_cast<MyGame*>(user);
    g->level = new LanelaScene("demos/demo-scene/assets/level.lnl");
    if (g->level->valid()) {
        std::printf("[cpp] scene '%s' has %u objects\n", g->level->name(), g->level->count());
        int player = g->level->find("Player");
        float pos[3] = {0, 0, 0};
        if (player >= 0 && g->level->position((unsigned)player, pos)) {
            std::printf("[cpp] Player at (%.0f, %.0f, %.0f), sprite %llu\n",
                        pos[0], pos[1], pos[2], g->level->sprite((unsigned)player));
        }
        int gem = g->level->find("Gem3");
        if (gem >= 0) g->level->color((unsigned)gem, g->gem_color);
    } else {
        std::printf("[cpp] warning: could not load scene (run from the repo root)\n");
    }
    lanela_game_play_tone(g->handle, 1, 523.25f, 0.12f, 0.15f);
}

static void on_update(void* user, float dt, float /*time*/) {
    MyGame* g = static_cast<MyGame*>(user);
    g->frames++;
    g->time += dt;
    // Orbit the gem around its starting position.
    g->gem_x = 240.0f + std::cos(g->time * 2.0f) * 40.0f;
    g->gem_y = 296.0f + std::sin(g->time * 2.0f) * 10.0f;
    // Play a note halfway through the run.
    if (g->frames == 30) {
        lanela_game_play_tone(g->handle, 1, 783.99f, 0.12f, 0.15f);
    }
}

static void on_render(void* user, lanela_framebuffer* fb, float dt) {
    MyGame* g = static_cast<MyGame*>(user);

    // Capture this frame's audio (playhead is at the current frame time).
    unsigned int frames = (unsigned int)(dt * 44100.0f);
    size_t base = g->audio.size();
    g->audio.resize(base + frames);
    lanela_game_render_audio(g->handle, g->audio.data() + base, frames);

    lanela_fb_clear(fb, 0.05f, 0.06f, 0.10f, 1.0f);

    // Bouncing ball driven by the game clock.
    float bx = 160.0f + std::cos(g->time * 2.0f) * 110.0f;
    float by = 100.0f + std::sin(g->time * 3.0f) * 60.0f;
    lanela_fb_circle(fb, (int)bx, (int)by, 12, 0.39f, 0.58f, 0.93f, 1.0f);

    // Gem, colored with the value read from the scene file.
    lanela_fb_circle(fb, (int)g->gem_x, (int)g->gem_y, 6,
                     g->gem_color[0], g->gem_color[1], g->gem_color[2], 1.0f);

    // A simple "floor" rectangle.
    lanela_fb_rect(fb, 0, 180, 320, 20, 0.24f, 0.29f, 0.36f, 1.0f);
}

static void on_resize(void* /*user*/, unsigned int width, unsigned int height) {
    std::printf("[cpp] resized to %ux%u\n", width, height);
}

int main() {
    std::error_code ec;
    std::filesystem::create_directories("out/cpp", ec);
    if (ec) {
        std::fprintf(stderr, "[cpp] ERROR: failed to create out/cpp: %s\n", ec.message().c_str());
        return 1;
    }

    MyGame game;
    lanela_game_config cfg;
    cfg.width = 320;
    cfg.height = 200;
    cfg.title = "lanela cpp game";
    cfg.fixed_dt = 1.0f / 60.0f;

    lanela_game_callbacks cb;
    cb.init = on_init;
    cb.update = on_update;
    cb.render = on_render;
    cb.resize = on_resize;
    cb.user_data = &game;

    lanela_game* g = lanela_game_create(&cfg, &cb);
    if (!g) {
        std::printf("[cpp] failed to create game\n");
        return 1;
    }
    game.handle = g;

    lanela_game_run(g, 60);
    std::printf("[cpp] ran %d frames, game time %.2fs\n", game.frames, lanela_game_time(g));

    lanela_framebuffer* fb = lanela_game_fb(g);
    if (!lanela_fb_export_png(fb, "out/cpp/game.png")) {
        std::fprintf(stderr, "[cpp] ERROR: failed to write out/cpp/game.png\n");
        lanela_game_destroy(g);
        delete game.level;
        return 1;
    }
    lanela_fb_ascii(fb, 64, 20);

    if (!game.audio.empty()) {
        if (!lanela_audio_write_wav(game.audio.data(), (unsigned int)game.audio.size(), 44100,
                                    "out/cpp/game_audio.wav")) {
            std::fprintf(stderr, "[cpp] ERROR: failed to write out/cpp/game_audio.wav\n");
            lanela_game_destroy(g);
            delete game.level;
            return 1;
        }
        std::printf("[cpp] recorded %zu audio samples -> out/cpp/game_audio.wav\n", game.audio.size());
    }

    // Standalone tone export, no game loop needed.
    if (!lanela_audio_tone_wav(1, 440.0f, 0.25f, 0.5f, 44100, "out/cpp/tone.wav")) {
        std::fprintf(stderr, "[cpp] ERROR: failed to write out/cpp/tone.wav\n");
        lanela_game_destroy(g);
        delete game.level;
        return 1;
    }

    lanela_game_destroy(g);
    delete game.level;

    std::printf("[cpp] wrote out/cpp/game.png, game_audio.wav, tone.wav\n");
    return 0;
}
