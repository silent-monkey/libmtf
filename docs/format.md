# MTF File Format

## File Strcture

MTF Files is a sequence of blocks. Fxt files always begin with the _header block_ and may optionlly end with the _end block_.
A typical Fxt file also has one _hierarchy block_ that describes.
It may also contains several _value data change block_ that store the real wave data.

- Header
- Block size must be multiple of 16 bytes.



The size of each block must be mutiple of 16 bytes, thus the size of the whole file must also be multiple of 16 bytes.

## Convention

- FXT File is always **little endian**.

## Block Format

```Rust
// assert!(size_of::<BlockHeader>() == 16);
#[repr(C)]
struct BlockHeader {
    block_sig: [u8; 4],
    block_flags: u32,
    block_size: u32,
    _reserved: u32 = 0,
}
```
- The size of block header is 16 byte.
- The field `block_sig` determines type of the block.
- The field `block_size` is the byte size of the block including the block header.
  As stated before, it must be mutiple of 16.
- The field `_reserved` is reserved for future use. It must be zero now.

NOTE: Even if big endienness is supported in the future,
fields in block header should be always little endian.
This enables partitioning MTF files into blocks without parsing the header.

### Known Block Signature

The following is the list of all currently defined block types:

- `['F', 'X', 'T', '\1']`: Header block
- `['P', 'A', 'D', '\0']`: Padding block
- `['E', 'N', 'D', '\0']`: Ending block

NOTE: the block signature of header block is always at the start of the file.
Therefore, is also acts as the magic number of MTF files.

## 

## Header Block

```Rust
struct HeaderBlock {
    // begin of block header
    block_type: [u8; 4] = ['F', 'X', 'T', '\1'],
    file_flags: FileFlags,
    block_size: u32,
    _reserved: u32 = 0,
    // end of block header

    dev_version: u32,
    _reserved2: u24 = 0,
    timescale: i8,

    start_time: u64,
    end_time: u64,
    timezero: i64,

    aux_offset: u64,
    block_table_offset: u64,
}

#[bitfield(u32)]
struct FileFlags {
    // LSB
    complete: bool,
    endianness: u1, // 0: LE, 1: BE
    strict: bool,
    self_contained: bool,

    _reserved: u12 = 0,
    // MSB
}
```
