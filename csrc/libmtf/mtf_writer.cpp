#include "mtf_writer.h"

#include <fcntl.h>
#include <unistd.h>

#include <cstdint>
#include <cassert>

static_assert(__BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__,
              "little-endian platform required");

static void write_zeroes(int fd, size_t size) {
    const size_t PAGE_SIZE = 4096;
    static const uint8_t ZERO_PAGE[PAGE_SIZE] = {};

    while (size > 0) {
        size_t write_size = (size > PAGE_SIZE ? PAGE_SIZE : size);
        write(fd, ZERO_PAGE, write_size);
        size -= write_size;
    }
}

namespace mtf_library {

using block_sig_t = uint32_t;

constexpr block_sig_t fourcc(uint8_t c0, uint8_t c1, uint8_t c2, uint8_t c3) {
    return static_cast<block_sig_t>(c0)
         | (static_cast<block_sig_t>(c1) << 8)
         | (static_cast<block_sig_t>(c2) << 16)
         | (static_cast<block_sig_t>(c3) << 24);
}

constexpr block_sig_t HEADER_BLOCK_SIG  = fourcc('M', 'T', 'F', '\x01');
constexpr block_sig_t PADDING_BLOCK_SIG = fourcc('P', 'A', 'D', '\0');
constexpr block_sig_t ENDING_BLOCK_SIG  = fourcc('E', 'N', 'D', '\0');

struct BlockHeader {
    block_sig_t sig;
    uint32_t    flags;
    uint32_t    size;
    uint32_t    reserved;
};

struct HeaderBlock {
    BlockHeader header;
    uint32_t dev_version;
    uint32_t reserved2_timescale;
    uint64_t start_time;
    uint64_t end_time;
    int64_t  timezero;
    uint64_t aux_offset;
    uint64_t block_table_offset;
};

constexpr size_t BLOCK_HEADER_SIZE = 16;
constexpr size_t HEADER_BLOCK_SIZE = 64;

static_assert(sizeof(BlockHeader) == BLOCK_HEADER_SIZE);
static_assert(sizeof(HeaderBlock) == HEADER_BLOCK_SIZE);

MtfWriter::~MtfWriter() = default;

class MtfWriterImpl : public MtfWriter {
public:
    explicit MtfWriterImpl(int fd)
        : m_fd(fd)
    {
        assert(fd >= 0);
    }

    ~MtfWriterImpl() override {
        close(m_fd);
    }

    void writeHeader(uint32_t flags, int8_t timescale,
                     uint64_t start_time, uint64_t end_time, int64_t timezero) override
    {
        HeaderBlock blk = {};
        blk.header.sig = HEADER_BLOCK_SIG;
        blk.header.flags    = flags;
        blk.header.size     = HEADER_BLOCK_SIZE;
        blk.header.reserved = 0;
        blk.dev_version          = DEV_VERSION;
        blk.reserved2_timescale  = static_cast<uint32_t>(static_cast<uint8_t>(timescale)) << 24;
        blk.start_time           = start_time;
        blk.end_time             = end_time;
        blk.timezero             = timezero;
        blk.aux_offset           = 0;
        blk.block_table_offset   = 0;

        write(m_fd, &blk, sizeof(blk));
    }

    void writePadding(size_t totalBlockSize) override {
        assert(totalBlockSize >= BLOCK_HEADER_SIZE && totalBlockSize % 16 == 0);

        BlockHeader hdr = {};
        hdr.sig = PADDING_BLOCK_SIG;
        hdr.size = static_cast<uint32_t>(totalBlockSize);
        write(m_fd, &hdr, sizeof(hdr));

        size_t zero_size = totalBlockSize - BLOCK_HEADER_SIZE;
        write_zeroes(m_fd, zero_size);
    }

    void writeEnd() override {
        BlockHeader hdr = {};
        hdr.sig = ENDING_BLOCK_SIG;
        hdr.size = BLOCK_HEADER_SIZE;
        write(m_fd, &hdr, sizeof(hdr));
    }

private:
    int m_fd;
};

std::unique_ptr<MtfWriter> createWriter(const std::string& path) {
    int fd = open(path.c_str(), O_WRONLY | O_CREAT | O_TRUNC, 0644);
    if (fd < 0) {
        return nullptr;
    }

    return std::make_unique<MtfWriterImpl>(fd);
}

} // namespace mtf_library
