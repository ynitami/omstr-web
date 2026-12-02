use std::collections::HashSet;

use crate::byte_reader::{ByteReader, OcadReadError};
use crate::file::{OcadFile, SYMBOL_BLOCK_SIZE};
use crate::structures::{OcadHeader, OcadSymbol};

impl OcadFile {
    pub const HIDDEN_SYMBOL_STATUS_BIT: u8 = 2;

    pub fn bytes_hiding_symbols(bytes: &[u8], numbers: &HashSet<i64>) -> Result<Vec<u8>, OcadReadError> {
        let mut reader = ByteReader::new(bytes);
        let header = OcadHeader::read(&mut reader)?;
        let mut copy = bytes.to_vec();
        for block in Self::block_chain(&mut reader, header.first_symbol_block, SYMBOL_BLOCK_SIZE)? {
            for slot in 0..256 {
                reader.seek(block + 4 + slot * 4)?;
                let position = reader.i32()? as i64;
                if position == 0 {
                    continue;
                }
                reader.seek(position + 4)?;
                let number = reader.i32()? as i64;
                if !numbers.contains(&number) {
                    continue;
                }
                let status = position + OcadSymbol::STATUS_OFFSET;
                if status >= copy.len() as i64 {
                    return Err(OcadReadError::OutOfBounds { offset: status, length: 1, file_size: copy.len() as i64 });
                }
                copy[status as usize] |= Self::HIDDEN_SYMBOL_STATUS_BIT;
            }
        }
        Ok(copy)
    }
}

impl OcadSymbol {
    pub const STATUS_OFFSET: i64 = 4 + 4 + 1 + 1 + 1;
}
