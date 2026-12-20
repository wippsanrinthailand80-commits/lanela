/* JNI bridge for the lanela Android app (plain C, no NDK headers needed). */
#include <jni.h>
#include <string.h>
#include "lanela.h"

JNIEXPORT jstring JNICALL
Java_com_lanela_demo_MainActivity_lanelaVersion(JNIEnv* env, jobject thiz) {
    (void)thiz;
    const char* v = lanela_version();
    return (*env)->NewStringUTF(env, v);
}

JNIEXPORT jboolean JNICALL
Java_com_lanela_demo_MainActivity_renderDemo(JNIEnv* env, jobject thiz, jstring jpath) {
    (void)thiz;
    const char* path = (*env)->GetStringUTFChars(env, jpath, NULL);
    if (path == NULL) return JNI_FALSE;

    lanela_framebuffer* fb = lanela_fb_create(320, 200);
    lanela_fb_clear(fb, 0.05f, 0.06f, 0.10f, 1.0f);
    lanela_fb_rect(fb, 20, 20, 120, 80, 0.20f, 0.35f, 0.85f, 1.0f);
    lanela_fb_circle(fb, 220, 100, 40, 1.0f, 0.5f, 0.0f, 1.0f);
    int ok = lanela_fb_export_png(fb, path);
    lanela_fb_destroy(fb);

    (*env)->ReleaseStringUTFChars(env, jpath, path);
    return ok ? JNI_TRUE : JNI_FALSE;
}
