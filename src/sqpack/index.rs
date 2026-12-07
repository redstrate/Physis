// SPDX-FileCopyrightText: 2023 Joshua Goins <josh@redstrate.com>
// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(clippy::identity_op)]
#![allow(unused_variables)] // for br(temp), meh

use std::io::Cursor;
use std::io::Read;
use std::io::Seek;
use std::io::SeekFrom;
use std::io::Write;

use crate::ByteBuffer;
use crate::ByteSpan;
use crate::ReadableFile;
use crate::WritableFile;
use crate::common::Platform;
use crate::crc::Jamcrc;
use crate::sqpack::SqPackHeader;
use binrw::BinRead;
use binrw::BinResult;
use binrw::BinWrite;
use binrw::Endian;
use binrw::Error;
use binrw::binrw;

#[binrw]
#[derive(Debug, Clone)]
pub struct SegementDescriptor {
    count: u32,
    offset: u32,
    size: u32,
    #[brw(pad_after = 40)]
    sha1_hash: [u8; 20],
}

/// The kind of index file.
#[binrw]
#[brw(repr = u32)]
#[repr(u32)]
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum IndexType {
    /// `.index` files.
    Index1 = 0,
    /// `.index2` files.
    Index2 = 2,
}

impl IndexType {
    /// Returns the file extension for this index type.
    pub fn file_extension(&self) -> &'static str {
        match self {
            IndexType::Index1 => "index",
            IndexType::Index2 => "index2",
        }
    }
}

#[binrw]
#[derive(Debug, Clone)]
pub struct SqPackIndexHeader {
    /// The size of this header in bytes.
    size: u32,

    #[brw(pad_after = 4)]
    file_descriptor: SegementDescriptor,

    // Count in this descriptor correlates to the number of dat files.
    data_descriptor: SegementDescriptor,

    unknown_descriptor: SegementDescriptor,

    #[brw(pad_after = 4)]
    folder_descriptor: SegementDescriptor,

    pub(crate) index_type: IndexType,

    #[brw(pad_before = 652)]
    #[brw(pad_after = 44)]
    // The SHA1 of the bytes immediately before this
    sha1_hash: [u8; 20],
}

/// Represents both kinds of index hashes.
#[derive(PartialEq, Debug, Clone, Copy)]
#[repr(C)]
pub enum Hash {
    /// Used by [IndexType::Index1].
    SplitPath { name: u32, path: u32 },
    /// Used by [IndexType::Index2].
    FullPath(u32),
}

impl BinRead for Hash {
    type Args<'a> = (&'a IndexType,);

    fn read_options<R: Read + Seek>(
        reader: &mut R,
        endian: Endian,
        index_type: Self::Args<'_>,
    ) -> BinResult<Self> {
        Ok(match index_type {
            (IndexType::Index1,) => {
                let first = <u32>::read_options(reader, endian, ())?;
                let second = <u32>::read_options(reader, endian, ())?;

                match endian {
                    Endian::Little => Self::SplitPath {
                        name: first,
                        path: second,
                    },
                    Endian::Big => Self::SplitPath {
                        name: second,
                        path: first,
                    },
                }
            }
            (IndexType::Index2,) => Self::FullPath(<u32>::read_options(reader, endian, ())?),
        })
    }
}

impl BinWrite for Hash {
    type Args<'a> = ();

    fn write_options<W: Write + Seek>(
        &self,
        writer: &mut W,
        endian: Endian,
        (): Self::Args<'_>,
    ) -> Result<(), Error> {
        match self {
            Hash::SplitPath { name, path } => {
                let (first, second) = match endian {
                    Endian::Little => (name, path),
                    Endian::Big => (path, name),
                };

                first.write_options(writer, endian, ())?;
                second.write_options(writer, endian, ())?;
            }
            Hash::FullPath(path) => {
                path.write_options(writer, endian, ())?;
            }
        }

        Ok(())
    }
}

/// Inner data struct for [FileEntry].
#[derive(Debug, Clone, Default)]
#[repr(C)]
pub struct FileEntryData {
    pub is_synonym: bool,
    pub data_file_id: u8,
    pub offset: u64,
}

impl BinRead for FileEntryData {
    type Args<'a> = ();

    fn read_options<R: Read + Seek>(
        reader: &mut R,
        endian: Endian,
        (): Self::Args<'_>,
    ) -> BinResult<Self> {
        let mut data = <u32>::read_options(reader, endian, ())?;
        if endian == Endian::Big {
            // Taken from Lumina, fixes reading from PS3 somehow?
            data = (data << 4) | ((data & 0x70000000) >> 27) | ((data & 0x80000000) >> 31);
        }

        Ok(Self {
            is_synonym: (data & 0b1) == 0b1,
            data_file_id: ((data & 0b1110) >> 1) as u8,
            offset: (data & !0xF) as u64 * 0x08,
        })
    }
}

impl BinWrite for FileEntryData {
    type Args<'a> = ();

    fn write_options<W: Write + Seek>(
        &self,
        writer: &mut W,
        endian: Endian,
        (): Self::Args<'_>,
    ) -> Result<(), Error> {
        // TODO: support synonym and data_file_id
        let data: u32 = self.offset.wrapping_div(0x08) as u32;

        // TODO: support big endian?

        data.write_options(writer, endian, ())
    }
}

/// Represents a file in [SqPackIndex].
#[binrw]
#[brw(import(index_type: &IndexType))]
#[derive(Debug, Clone)]
pub struct FileEntry {
    #[br(args(index_type))]
    pub hash: Hash,

    pub data: FileEntryData,

    #[br(temp)]
    #[bw(calc = 0)]
    #[brw(if(*index_type == IndexType::Index1))]
    padding: u32,
}

impl FileEntry {
    pub fn size_for_type(index_type: IndexType) -> u32 {
        match index_type {
            IndexType::Index1 => 16,
            IndexType::Index2 => 8,
        }
    }
}

#[binrw]
#[derive(Debug, Clone)]
pub struct DataEntry {
    // A bunch of 0xFFFFFFFF
    unk: [u8; 256],
}

#[binrw]
#[derive(Debug, Clone)]
pub struct FolderEntry {
    hash: u32,
    files_offset: u32,
    // Divide by 0x10 to get the number of files
    #[brw(pad_after = 4)]
    total_files_size: u32,
}

/// SqPack index file, usually with the `.index` or `.index2` file extension.
///
/// As the name implies, this is a "table of contents" into [super::SqPackData] files.
#[binrw]
#[derive(Debug, Clone)]
pub struct SqPackIndex {
    sqpack_header: SqPackHeader,

    #[br(seek_before = SeekFrom::Start(sqpack_header.size.into()))]
    index_header: SqPackIndexHeader,

    #[br(seek_before = SeekFrom::Start(index_header.file_descriptor.offset.into()), count = index_header.file_descriptor.size / FileEntry::size_for_type(index_header.index_type), args { inner: (&index_header.index_type,) })]
    #[bw(args(&index_header.index_type,))]
    pub entries: Vec<FileEntry>,

    #[br(seek_before = SeekFrom::Start(index_header.data_descriptor.offset.into()))]
    #[br(count = index_header.data_descriptor.size / 256)]
    data_entries: Vec<DataEntry>,

    /*#[br(seek_before = SeekFrom::Start(index_header.unknown_descriptor.offset.into()))]
     *    #[br(count = index_header.unknown_descriptor.size / 16)]
     *    pub unknown_entries: Vec<IndexHashTableEntry>,*/
    #[br(seek_before = SeekFrom::Start(index_header.folder_descriptor.offset.into()))]
    #[br(count = index_header.folder_descriptor.size / 16)]
    folder_entries: Vec<FolderEntry>,
}

const CRC: Jamcrc = Jamcrc::new();

impl SqPackIndex {
    /// Calculates a partial hash for `path`.
    pub fn calculate_partial_hash(path: &str) -> u32 {
        let lowercase = path.to_lowercase();

        CRC.checksum(lowercase.as_bytes())
    }

    /// Calculates a hash for `index` files for `path`.
    pub fn calculate_hash(&self, path: &str) -> Option<Hash> {
        let lowercase = path.to_lowercase();

        match &self.index_header.index_type {
            IndexType::Index1 => {
                if let Some(pos) = lowercase.rfind('/') {
                    let (directory, filename) = lowercase.split_at(pos);

                    let path = CRC.checksum(directory.as_bytes());
                    let name = CRC.checksum(&filename.as_bytes()[1..filename.len()]);

                    Some(Hash::SplitPath { name, path })
                } else {
                    // This is unexpected, why is the file sitting outside of a folder?
                    None
                }
            }
            IndexType::Index2 => Some(Hash::FullPath(CRC.checksum(lowercase.as_bytes()))),
        }
    }

    /// Checks if the file at `path` exists.
    pub fn exists(&self, path: &str) -> bool {
        let Some(hash) = self.calculate_hash(path) else {
            return false;
        };
        self.entries.iter().any(|s| s.hash == hash)
    }

    /// Returns the [FileEntry] for `path`.
    pub fn find_entry(&self, path: &str) -> Option<&FileEntry> {
        let hash = self.calculate_hash(path)?;
        self.find_entry_from_hash(hash)
    }

    /// Returns the [FileEntry] for `hash`.
    pub fn find_entry_from_hash(&self, hash: Hash) -> Option<&FileEntry> {
        self.entries.iter().find(|s| s.hash == hash)
    }

    /// Returns the hash for `offset`.
    pub fn find_entry_from_offset(&self, offset: u64) -> Option<Hash> {
        if let Some(entry) = self.entries.iter().find(|s| s.data.offset == offset) {
            return Some(entry.hash);
        }

        None
    }
}

impl ReadableFile for SqPackIndex {
    fn from_existing(platform: Platform, buffer: ByteSpan) -> crate::Result<Self> {
        let endianness = platform.endianness();
        let mut cursor = Cursor::new(buffer);

        Ok(Self::read_options(&mut cursor, endianness, ())?)
    }
}

impl WritableFile for SqPackIndex {
    fn write_to_buffer(&self, platform: Platform) -> crate::Result<ByteBuffer> {
        let mut buffer = ByteBuffer::new();

        {
            let mut cursor = Cursor::new(&mut buffer);
            self.write_options(&mut cursor, platform.endianness(), ())?;
        }

        Ok(buffer)
    }
}

#[cfg(test)]
mod tests {
    use std::{io::Cursor, path::PathBuf};

    use binrw::BinWrite;

    use super::*;

    #[test]
    fn test_index_invalid() {
        let mut d = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        d.push("resources/tests");
        d.push("random");

        // Feeding it invalid data should not panic
        let _ = SqPackIndex::from_existing(Platform::Win32, &std::fs::read(d).unwrap());
    }

    #[test]
    fn readwrite_index1_file_entry() {
        let data = [
            0xEF, 0x02, 0x50, 0x1C, 0x68, 0xCF, 0x4E, 0x00, 0x60, 0x01, 0x6E, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ];

        let mut cursor = Cursor::new(&data);

        let file_entry =
            FileEntry::read_options(&mut cursor, Endian::Little, (&IndexType::Index1,)).unwrap();

        let expected_hash = Hash::SplitPath {
            name: 475005679,
            path: 5164904,
        };
        assert_eq!(file_entry.hash, expected_hash);
        assert!(!file_entry.data.is_synonym);
        assert_eq!(file_entry.data.data_file_id, 0);
        assert_eq!(file_entry.data.offset, 57674496);

        // Ensure if we write this it's identica'
        let mut new_data = Vec::new();
        {
            let mut write_cursor = Cursor::new(&mut new_data);
            file_entry
                .write_options(&mut write_cursor, Endian::Little, (&IndexType::Index1,))
                .unwrap();
        }

        assert_eq!(new_data, data);
    }

    #[test]
    fn test_ensure_index1_size() {
        let mut cursor = Cursor::new(Vec::new());
        FileEntry::write_options(
            &FileEntry {
                hash: Hash::SplitPath { name: 0, path: 0 },
                data: Default::default(),
            },
            &mut cursor,
            Endian::Little,
            (&IndexType::Index1,),
        )
        .unwrap();
        assert_eq!(
            cursor.into_inner().len(),
            FileEntry::size_for_type(IndexType::Index1) as usize
        );
    }

    #[test]
    fn test_ensure_index2_size() {
        let mut cursor = Cursor::new(Vec::new());
        FileEntry::write_options(
            &FileEntry {
                hash: Hash::FullPath(0),
                data: Default::default(),
            },
            &mut cursor,
            Endian::Little,
            (&IndexType::Index2,),
        )
        .unwrap();
        assert_eq!(
            cursor.into_inner().len(),
            FileEntry::size_for_type(IndexType::Index2) as usize
        );
    }
}
