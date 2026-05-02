use std::fmt;

use zerocopy::{FromBytes, Immutable, KnownLayout};

pub const BLOCK_HEADER_SIZE: usize = 16;
pub const HEADER_BLOCK_SIZE: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromBytes, Immutable, KnownLayout)]
#[repr(transparent)]
pub struct BlockSig(pub u32);

const fn fourcc(sig: &[u8; 4]) -> BlockSig {
    BlockSig(u32::from_le_bytes(*sig))
}

impl BlockSig {
    pub const HEADER: Self = fourcc(b"MTF\x01");
    pub const PADDING: Self = fourcc(b"PAD\0");
    pub const ENDING: Self = fourcc(b"END\0");
}

#[derive(Debug, Clone, Copy, FromBytes, Immutable, KnownLayout)]
#[repr(C)]
pub struct BlockHeader {
    pub sig: BlockSig,
    pub flags: u32,
    pub size: u32,
    pub reserved: u32,
}

#[derive(Debug, Clone, Copy, FromBytes, Immutable, KnownLayout)]
pub struct FileFlags(u32);

impl FileFlags {
    pub fn complete(&self) -> bool {
        self.0 & 1 != 0
    }
    pub fn big_endian(&self) -> bool {
        (self.0 >> 1) & 1 != 0
    }
    pub fn strict(&self) -> bool {
        (self.0 >> 2) & 1 != 0
    }
    pub fn self_contained(&self) -> bool {
        (self.0 >> 3) & 1 != 0
    }
}

impl fmt::Display for FileFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut flags = Vec::new();
        if self.complete() {
            flags.push("complete");
        }
        if self.big_endian() {
            flags.push("big_endian");
        }
        if self.strict() {
            flags.push("strict");
        }
        if self.self_contained() {
            flags.push("self_contained");
        }
        if flags.is_empty() {
            write!(f, "none")
        } else {
            write!(f, "{}", flags.join(", "))
        }
    }
}

#[derive(Debug, Clone, Copy, FromBytes, Immutable, KnownLayout)]
#[repr(C)]
pub struct HeaderBlock {
    pub header: BlockHeader,
    pub dev_version: u32,
    pub _reserved: [u8; 3],
    pub timescale: i8,
    pub start_time: u64,
    pub end_time: u64,
    pub timezero: i64,
    pub aux_offset: u64,
    pub block_table_offset: u64,
}

impl HeaderBlock {
    pub fn file_flags(&self) -> FileFlags {
        FileFlags(self.header.flags)
    }
}

const _: () = assert!(size_of::<HeaderBlock>() == HEADER_BLOCK_SIZE);

#[derive(Debug)]
pub enum ParseError {
    TooSmall,
    UnalignedSize(usize),
    MissingHeader,
    TruncatedBlock(usize),
    InvalidBlockSize(u64, u32),
    UnalignedBlock(u64, u32),
    BlockOutOfBounds(u64, u32),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::TooSmall => write!(f, "file too small (less than 16 bytes)"),
            ParseError::UnalignedSize(s) => write!(f, "file size {} not multiple of 16", s),
            ParseError::MissingHeader => write!(f, "header block not found at start of file"),
            ParseError::TruncatedBlock(off) => {
                write!(f, "truncated block header at offset {}", off)
            }
            ParseError::InvalidBlockSize(off, sz) => {
                write!(f, "block at offset {} has invalid size {}", off, sz)
            }
            ParseError::UnalignedBlock(off, sz) => {
                write!(f, "block at offset {} size {} not multiple of 16", off, sz)
            }
            ParseError::BlockOutOfBounds(off, sz) => {
                write!(f, "block at offset {} size {} exceeds file bounds", off, sz)
            }
        }
    }
}

impl std::error::Error for ParseError {}
