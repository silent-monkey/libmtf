use crate::mtf::{BlockHeader, BlockSig, HeaderBlock};
use anyhow::ensure;
use std::io::{self, Write};
use zerocopy::FromBytes;

pub fn dump_to(w: &mut dyn Write, data: &[u8]) -> anyhow::Result<()> {
    let blocks = dump_file_skeleton(w, data)?;
    let mut header = false;

    for (idx, block) in blocks.iter().enumerate() {
        match block.sig {
            BlockSig::HEADER => {
                writeln!(w, "header_block_{idx}:")?;
                if header {
                    writeln!(w, "  error: \"header block already parsed, skipped\"")?;
                    continue;
                }
                dump_header_block(w, block.data(data))?;
                header = true;
            }
            BlockSig::PADDING => {
                writeln!(w, "padding_block_{idx}:")?;
            }
            BlockSig::ENDING => {
                writeln!(w, "ending_block_{idx}:")?;
            }
            _ => {
                writeln!(w, "unknown_block_{idx}:")?;
                writeln!(w, "  sig: {}", block.sig.display())?;
                writeln!(w, "  error: \"unknown block is skipped\"")?;
            }
        }
    }

    Ok(())
}

struct Block {
    sig: BlockSig,
    flags: u32,
    offset: usize,
    size: usize,
}

impl Block {
    pub fn data<'a>(&self, file_data: &'a [u8]) -> &'a [u8] {
        &file_data[self.offset..][..self.size]
    }
}

fn dump_file_skeleton(w: &mut dyn Write, data: &[u8]) -> anyhow::Result<Vec<Block>> {
    let mut blocks = vec![];
    let mut offset = 0;

    writeln!(w, "file:")?;
    writeln!(w, "  size: {}", data.len())?;
    writeln!(w, "  blocks:")?;

    while offset < data.len() {
        let rest = &data[offset..];
        ensure!(size_of::<BlockHeader>() <= rest.len());
        let (block_hdr, _) = BlockHeader::ref_from_prefix(rest).unwrap();
        // dbg!(block_hdr);
        ensure!(block_hdr.size % 16 == 0);
        ensure!((block_hdr.size as usize) <= rest.len());

        writeln!(w, "  - sig: {}", block_hdr.sig.display())?;
        writeln!(w, "    flags: {:#x}", block_hdr.flags)?;
        writeln!(w, "    offset: {}", offset)?;
        writeln!(w, "    size: {}", block_hdr.size)?;

        blocks.push(Block {
            sig: block_hdr.sig,
            flags: block_hdr.flags,
            offset,
            size: block_hdr.size as usize,
        });
        offset += block_hdr.size as usize;
    }

    Ok(blocks)
}

fn dump_header_block(w: &mut dyn Write, block_data: &[u8]) -> io::Result<()> {
    let h = HeaderBlock::ref_from_bytes(block_data).unwrap();
    writeln!(w, "  file_flags: {}", h.file_flags())?;
    writeln!(w, "  dev_version: {}", h.dev_version)?;
    writeln!(w, "  timescale: {}", h.timescale)?;
    writeln!(w, "  start_time: {}", h.start_time)?;
    writeln!(w, "  end_time: {}", h.end_time)?;
    writeln!(w, "  timezero: {}", h.timezero)?;
    Ok(())
}

struct BlockSigDisplay(u32);

impl std::fmt::Display for BlockSigDisplay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let bytes: [u8; 4] = self.0.to_le_bytes();
        write!(
            f,
            "['{}', '{}', '{}', '{}']",
            bytes[0].escape_ascii(),
            bytes[1].escape_ascii(),
            bytes[2].escape_ascii(),
            bytes[3].escape_ascii()
        )
    }
}

impl BlockSig {
    pub fn display(&self) -> BlockSigDisplay {
        BlockSigDisplay(self.0)
    }
}
