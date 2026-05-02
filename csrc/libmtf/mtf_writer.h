#pragma once

#include <cstdint>
#include <memory>
#include <string>

namespace mtf_library {

constexpr uint32_t DEV_VERSION = 1;

enum FileFlag : uint32_t {
    FLAG_COMPLETE       = 1u << 0,
    FLAG_BIG_ENDIAN     = 1u << 1,
    FLAG_STRICT         = 1u << 2,
    FLAG_SELF_CONTAINED = 1u << 3,
};

class MtfWriter {
public:
    virtual ~MtfWriter();

    virtual void writeHeader(uint32_t flags, int8_t timescale,
                             uint64_t start_time, uint64_t end_time, int64_t timezero) = 0;

    virtual void writePadding(size_t totalBlockSize) = 0;
    virtual void writeEnd() = 0;
};

std::unique_ptr<MtfWriter> createWriter(const std::string& path);

} // namespace mtf_library
