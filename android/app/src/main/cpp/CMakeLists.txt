cmake_minimum_required(VERSION 3.22)
project(lanela-jni CXX)

add_library(lanela_jni SHARED lanela_jni.cpp)
add_library(lanela_capi SHARED IMPORTED)
set_target_properties(lanela_capi PROPERTIES
    IMPORTED_LOCATION "${CMAKE_CURRENT_SOURCE_DIR}/../jniLibs/${ANDROID_ABI}/liblanela_capi.so"
)
target_include_directories(lanela_jni PRIVATE ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(lanela_jni lanela_capi log)
