// C++ example using the lanela C ABI.
// Compile after building lanela-capi:
//   cargo build -p lanela-capi --release
//   clang++ examples/cpp_hello.cpp -I../include -L../target/release -llanela_capi -o cpp_hello

#include "lanela.h"
#include <cstdio>
#include <filesystem>
#include <system_error>

int main() {
    std::printf("lanela version: %s\n", lanela_version());

    LanelaFramebuffer fb(320, 200);
    fb.clear(0.05f, 0.06f, 0.10f);
    fb.rect(20, 20, 120, 80, 0.20f, 0.35f, 0.85f);
    fb.circle(220, 100, 40, 1.0f, 0.5f, 0.0f);
    fb.line(0, 0, 320, 200, 1.0f, 1.0f, 1.0f);

    fb.ascii(80, 25);

    std::error_code ec;
    std::filesystem::create_directories("out/cpp", ec);
    if (ec) {
        std::fprintf(stderr, "[C++] ERROR: failed to create out/cpp: %s\n", ec.message().c_str());
        return 1;
    }
    if (!fb.save("out/cpp/hello.png")) {
        std::fprintf(stderr, "[C++] ERROR: failed to write out/cpp/hello.png\n");
        return 1;
    }
    std::printf("[C++] wrote out/cpp/hello.png\n");
    return 0;
}
