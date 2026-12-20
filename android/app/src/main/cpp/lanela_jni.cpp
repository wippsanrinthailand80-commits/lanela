// JNI bridge: lets a Java/Kotlin Android app drive the lanela C ABI.
#include <jni.h>
#include <android/log.h>
#include "lanela.h"

#define LOG_TAG "lanela"
#define LOGI(...) __android_log_print(ANDROID_LOG_INFO, LOG_TAG, __VA_ARGS__)

extern "C" {

JNIEXPORT jstring JNICALL
Java_com_lanela_demo_MainActivity_lanelaVersion(JNIEnv* env, jobject /*this*/) {
    return env->NewStringUTF(lanela_version());
}

JNIEXPORT jboolean JNICALL
Java_com_lanela_demo_MainActivity_renderDemo(
        JNIEnv* env, jobject /*this*/, jstring jpath) {
    const char* path = env->GetStringUTFChars(jpath, nullptr);
    LanelaFramebuffer fb(320, 200);
    fb.clear(0.05f, 0.06f, 0.10f);
    fb.rect(20, 20, 120, 80, 0.20f, 0.35f, 0.85f);
    fb.circle(220, 100, 40, 1.0f, 0.5f, 0.0f);
    bool ok = fb.save(path);
    env->ReleaseStringUTFChars(jpath, path);
    LOGI("renderDemo: %s", ok ? "ok" : "failed");
    return ok ? JNI_TRUE : JNI_FALSE;
}

} // extern "C"
