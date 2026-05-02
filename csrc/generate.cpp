#include <cstdio>
#include <cstring>
#include <memory>

#include "mtf_writer.h"

using namespace mtf_library;

static void writeMinimal(MtfWriter* w);
static void writeWithPad(MtfWriter* w);
static void writeFull(MtfWriter* w);

int main(int argc, char* argv[]) {
    if (argc != 3) {
        fprintf(stderr, "usage: %s <minimal|with-pad|full> <output.mtf>\n", argv[0]);
        return 1;
    }

    const char* mode = argv[1];
    const char* path = argv[2];

    auto writer = createWriter(path);
    if (writer == nullptr) {
        fprintf(stderr, "failed to open for write: %s\n", path);
        return 1;
    }

    if (strcmp(mode, "minimal") == 0) {
        writeMinimal(writer.get());
    } else if (strcmp(mode, "with-pad") == 0) {
        writeWithPad(writer.get());
    } else if (strcmp(mode, "full") == 0) {
        writeFull(writer.get());
    } else {
        fprintf(stderr, "unknown mode: %s\n", mode);
        return 1;
    }

    printf("wrote %s (%s)\n", path, mode);
    return 0;
}

static void writeMinimal(MtfWriter* w) {
    w->writeHeader(FLAG_COMPLETE, -9, 0, 1000, 0);
}

static void writeWithPad(MtfWriter* w) {
    w->writeHeader(FLAG_COMPLETE, -9, 0, 1000, 0);
    w->writePadding(32);
}

static void writeFull(MtfWriter* w) {
    w->writeHeader(FLAG_COMPLETE, -9, 0, 1000, 0);
    w->writePadding(48);
    w->writePadding(32);
    w->writeEnd();
}
