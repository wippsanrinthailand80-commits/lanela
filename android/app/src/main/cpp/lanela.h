/*
 * lanela.h - C/C++ header for the lanela engine C ABI.
 *
 * The engine itself is written in Rust; this header lets C++ applications
 * drive the software renderer and framebuffer directly.
 */

#ifndef LANELA_H
#define LANELA_H

#ifdef __cplusplus
extern "C" {
#endif

typedef struct lanela_framebuffer lanela_framebuffer;

/* Engine */
const char* lanela_version(void);

/* Framebuffer lifecycle */
lanela_framebuffer* lanela_fb_create(unsigned int width, unsigned int height);
void                lanela_fb_destroy(lanela_framebuffer* fb);
unsigned int        lanela_fb_width(lanela_framebuffer* fb);
unsigned int        lanela_fb_height(lanela_framebuffer* fb);

/* Drawing (colors are floats in [0,1]) */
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

/* Output */
int  lanela_fb_export_png(lanela_framebuffer* fb, const char* path);
void lanela_fb_ascii(lanela_framebuffer* fb, unsigned int cols, unsigned int rows);

#ifdef __cplusplus
}

/* Optional RAII wrapper for C++ users. */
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
#endif /* __cplusplus */

#endif /* LANELA_H */
