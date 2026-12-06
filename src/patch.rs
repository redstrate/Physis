// SPDX-FileCopyrightText: 2023 Joshua Goins <josh@redstrate.com>
// SPDX-License-Identifier: GPL-3.0-or-later

use core::cmp::min;
use std::cmp::max;
use std::fs;
use std::fs::{File, OpenOptions, read, read_dir};
use std::io::{BufWriter, Cursor, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::ByteBuffer;
use binrw::{BinRead, BinResult, Endian};
use binrw::{BinWrite, binrw};
use zlib_rs::{InflateConfig, ReturnCode, decompress_slice};

use crate::common::Platform;
use crate::common_file_operations::{read_bool_from, read_string, write_bool_as, write_string};
use crate::sqpack::{read_data_block_patch, write_data_block_patch};

#[binrw]
#[derive(Clone, Debug)]
#[brw(little)]
struct PatchHeader {
    #[br(temp)]
    #[bw(calc = *b"ZIPATCH")]
    #[brw(pad_before = 1)]
    #[brw(pad_after = 4)]
    #[br(assert(magic == *b"ZIPATCH"))]
    magic: [u8; 7],
}

#[binrw]
#[allow(dead_code)]
#[brw(little)]
#[derive(Clone, Debug)]
pub struct PatchChunk {
    #[brw(big)]
    size: u32,
    pub chunk_type: ChunkType,
    #[br(if(chunk_type != ChunkType::EndOfFile))]
    #[bw(if(*chunk_type != ChunkType::EndOfFile))]
    crc32: u32,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
pub enum ChunkType {
    #[brw(magic = b"FHDR")]
    FileHeader(
        #[brw(pad_before = 2)]
        #[brw(pad_after = 1)]
        FileHeaderChunk,
    ),
    #[brw(magic = b"APLY")]
    ApplyOption(ApplyOptionChunk),
    #[brw(magic = b"ADIR")]
    AddDirectory(DirectoryChunk),
    #[brw(magic = b"DELD")]
    DeleteDirectory(DirectoryChunk),
    #[brw(magic = b"SQPK")]
    Sqpk(SqpkChunk),
    #[brw(magic = b"ETRY")]
    Entry(EntryChunks),
    #[brw(magic = b"EOF_")]
    EndOfFile,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
pub enum FileHeaderChunk {
    #[brw(magic = 2u8)]
    Version2(FileHeaderChunk2),
    #[brw(magic = 3u8)]
    Version3(FileHeaderChunk3),
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
#[brw(big)]
pub struct FileHeaderChunk2 {
    #[br(count = 4)]
    #[br(map = read_string)]
    #[bw(map = write_string)]
    name: String,

    #[brw(pad_before = 8)]
    depot_hash: u32,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
#[brw(big)]
pub struct FileHeaderChunk3 {
    #[br(count = 4)]
    #[br(map = read_string)]
    #[bw(map = write_string)]
    name: String,

    entry_files: u32,

    add_directories: u32,
    delete_directories: u32,
    delete_data_size: u32,
    delete_data_size_2: u32,
    minor_version: u32,
    /// The "name" of the repository in integer form. For example, the Global FFXIV repository is 4E9A232B.
    repository_name: u32,
    commands: u32,
    sqpk_add_commands: u32,
    sqpk_delete_commands: u32,
    sqpk_expand_commands: u32,
    sqpk_header_commands: u32,
    #[brw(pad_after = 0xB8)]
    sqpk_file_commands: u32,
}

#[binrw]
#[brw(repr = u32)]
#[brw(big)]
#[repr(u32)]
#[derive(PartialEq, Debug, Clone)]
pub enum ApplyOption {
    IgnoreMissing = 1,
    IgnoreOldMismatch = 2,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
pub struct ApplyOptionChunk {
    #[brw(pad_after = 4)]
    option: ApplyOption,
    #[brw(big)]
    value: u32,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
pub struct DirectoryChunk {
    #[br(temp)]
    #[brw(big)]
    #[bw(calc = name.len() as u32 + 1)]
    name_length: u32,

    #[brw(pad_after = 8)]
    #[br(count = name_length)]
    #[br(map = read_string)]
    #[bw(map = write_string)]
    name: String,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
pub enum SqpkOperation {
    #[brw(magic = b'A')]
    AddData(SqpkAddData),
    #[brw(magic = b'D')]
    DeleteData(SqpkDeleteData),
    #[brw(magic = b'E')]
    ExpandData(SqpkDeleteData),
    #[brw(magic = b'F')]
    FileOperation(SqpkFileOperationData),
    #[brw(magic = b'H')]
    HeaderUpdate(SqpkHeaderUpdateData),
    #[brw(magic = b'X')]
    PatchInfo(SqpkPatchInfo),
    #[brw(magic = b'T')]
    TargetInfo(SqpkTargetInfo),
    #[brw(magic = b'I')]
    Index(SqpkIndex),
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
pub struct SqpkPatchInfo {
    status: u8,
    #[brw(pad_after = 1)]
    version: u8,

    #[brw(big)]
    install_size: u64,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
pub enum SqpkFileOperation {
    #[brw(magic = b'A')]
    AddFile,
    #[brw(magic = b'R')]
    RemoveAll,
    #[brw(magic = b'D')]
    DeleteFile,
    #[brw(magic = b'M')]
    MakeDirTree,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
#[brw(big)]
pub struct SqpkAddData {
    #[brw(pad_before = 3)]
    pub main_id: u16,
    pub sub_id: u16,
    pub file_id: u32,

    #[br(map = | x : u32 | (x as u64) << 7 )]
    pub block_offset: u64,
    #[br(map = | x : u32 | (x as u64) << 7 )]
    block_number: u64,
    #[br(map = | x : u32 | (x as u64) << 7 )]
    block_delete_number: u64,

    #[br(count = block_number)]
    pub block_data: Vec<u8>,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
#[brw(big)]
pub struct SqpkDeleteData {
    #[brw(pad_before = 3)]
    main_id: u16,
    sub_id: u16,
    file_id: u32,

    #[br(map = | x : u32 | (x as u64) << 7 )]
    block_offset: u64,
    #[brw(pad_after = 4)]
    block_number: u32,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
pub enum TargetFileKind {
    #[brw(magic = b'D')]
    Dat,
    #[brw(magic = b'I')]
    Index,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
pub enum TargetHeaderKind {
    #[brw(magic = b'V')]
    Version,
    #[brw(magic = b'I')]
    Index,
    #[brw(magic = b'D')]
    Data,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
#[brw(big)]
pub struct SqpkHeaderUpdateData {
    pub file_kind: TargetFileKind,
    pub header_kind: TargetHeaderKind,

    #[brw(pad_before = 1)]
    main_id: u16,
    sub_id: u16,
    file_id: u32,

    #[br(count = 1024)]
    pub header_data: Vec<u8>,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
#[brw(big)]
pub struct SqpkFileOperationData {
    #[brw(pad_after = 2)]
    pub operation: SqpkFileOperation,

    offset: u64,
    file_size: u64,

    // Note: counts the \0 at the end... for some reason
    #[br(temp)]
    #[bw(calc = path.len() as u32 + 1)]
    path_length: u32,

    #[brw(pad_after = 2)]
    expansion_id: u16,

    #[br(count = path_length)]
    #[br(map = read_string)]
    #[bw(map = write_string)]
    pub path: String,

    #[br(if(operation == SqpkFileOperation::AddFile), parse_with = read_file_operation_data, args(file_size,))]
    pub data: Vec<u8>,
}

#[binrw::parser(reader)]
fn read_file_operation_data(file_size: u64) -> BinResult<Vec<u8>> {
    let mut data: Vec<u8> = Vec::with_capacity(file_size as usize);

    while data.len() < file_size as usize {
        // NOTE: The data is always in little endian
        data.append(&mut read_data_block_patch(reader, Endian::Little)?);
    }

    Ok(data)
}

#[binrw]
#[repr(C)]
#[derive(PartialEq, Debug, Clone)]
#[brw(big)]
pub struct SqpkTargetInfo {
    #[brw(pad_before = 3)]
    #[brw(pad_size_to = 2)]
    platform: Platform, // Platform is read as a u16, but the enum is u8
    unk1: i16, // TODO: unsure what this is, it doesn't seem to correlate to region
    #[br(map = read_bool_from::<u16>)]
    #[bw(map = write_bool_as::<u16>)]
    is_debug: bool,
    version: u16,
    #[brw(little)]
    deleted_data_size: u64,
    #[brw(little)]
    #[brw(pad_after = 96)]
    seek_count: u64,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
pub enum SqpkIndexCommand {
    #[brw(magic = b'A')]
    Add,
    #[brw(magic = b'D')]
    Delete,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
#[brw(big)]
pub struct SqpkIndex {
    command: SqpkIndexCommand,
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    is_synonym: bool,

    #[brw(pad_before = 1)]
    file_hash: u64,

    block_offset: u32,
    #[brw(pad_after = 8)] // data?
    block_number: u32,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
#[brw(big)]
pub struct SqpkChunk {
    size: u32,
    pub operation: SqpkOperation,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
#[brw(little)]
pub struct EntryChunks {
    #[bw(calc = path.len() as u32)]
    #[brw(big)]
    path_size: u32,

    #[br(count = path_size)]
    #[br(map = read_string)]
    #[bw(map = write_string)]
    path: String,

    #[brw(big)]
    #[bw(calc = chunks.len() as u32)]
    count: u32,

    #[br(count = count)]
    chunks: Vec<EntryChunk>,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
pub enum EntryOperation {
    #[brw(magic = b'A')]
    Add,
    #[brw(magic = b'D')]
    Delete,
    #[brw(magic = b'M')]
    Modify,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
pub enum EntryCompressionMode {
    #[brw(magic = b'N')]
    NoCompression,
    #[brw(magic = b'Z')]
    ZLib,
}

#[binrw]
#[derive(PartialEq, Debug, Clone)]
#[brw(little)]
pub struct EntryChunk {
    #[brw(pad_size_to = 4)]
    operation: EntryOperation,
    prev_hash: [u8; 20],
    next_hash: [u8; 20],
    #[brw(pad_size_to = 4)]
    compression_mode: EntryCompressionMode,
    #[bw(calc = data.len() as u32)]
    #[brw(big)]
    size: u32,
    #[brw(big)]
    prev_size: u32,
    #[brw(big)]
    next_size: u32,
    #[br(count = size)]
    data: Vec<u8>,
}

static WIPE_BUFFER: [u8; 1 << 16] = [0; 1 << 16];

fn wipe(mut file: &File, length: usize) -> crate::Result<()> {
    let mut length: usize = length;
    while length > 0 {
        let num_bytes = min(WIPE_BUFFER.len(), length);
        file.write_all(&WIPE_BUFFER[0..num_bytes])?;
        length -= num_bytes;
    }

    Ok(())
}

fn wipe_from_offset(mut file: &File, length: usize, offset: u64) -> crate::Result<()> {
    file.seek(SeekFrom::Start(offset))?;
    wipe(file, length)
}

fn write_empty_file_block_at(mut file: &File, offset: u64, block_number: u64) -> crate::Result<()> {
    wipe_from_offset(file, (block_number << 7) as usize, offset)?;

    file.seek(SeekFrom::Start(offset))?;

    let block_size: i32 = 1 << 7;
    file.write_all(block_size.to_le_bytes().as_slice())?;

    let unknown: i32 = 0;
    file.write_all(unknown.to_le_bytes().as_slice())?;

    let file_size: i32 = 0;
    file.write_all(file_size.to_le_bytes().as_slice())?;

    let num_blocks: i32 = (block_number - 1).try_into().unwrap_or_default();
    file.write_all(num_blocks.to_le_bytes().as_slice())?;

    let used_blocks: i32 = 0;
    file.write_all(used_blocks.to_le_bytes().as_slice())?;

    Ok(())
}

fn get_expansion_folder_sub(sub_id: u16) -> String {
    let expansion_id = sub_id >> 8;

    get_expansion_folder(expansion_id)
}

fn get_expansion_folder(id: u16) -> String {
    match id {
        0 => "ffxiv".to_string(),
        n => format!("ex{}", n),
    }
}

fn recurse(path: impl AsRef<Path>) -> Vec<PathBuf> {
    let Ok(entries) = read_dir(path) else {
        return vec![];
    };
    entries
        .flatten()
        .flat_map(|entry| {
            let Ok(meta) = entry.metadata() else {
                return vec![];
            };
            if meta.is_dir() {
                return recurse(entry.path());
            }
            if meta.is_file() {
                return vec![entry.path()];
            }
            vec![]
        })
        .collect()
}

#[derive(Clone, Debug)]
pub struct ZiPatch {
    pub chunks: Vec<PatchChunk>,
}

impl ZiPatch {
    /// Applies a boot or a game patch to the specified _data_dir_.
    pub fn apply(data_dir: &str, patch_path: &str) -> crate::Result<()> {
        let mut file = File::open(patch_path)?;

        let file_length = file.metadata()?.len();

        PatchHeader::read(&mut file)?;

        let mut target_info: Option<SqpkTargetInfo> = None;

        loop {
            // for 1.x patches, break at the end because it doesn't have an EOF marker
            if file.stream_position()? == file_length {
                return Ok(());
            }

            let chunk = PatchChunk::read(&mut file)?;

            match chunk.chunk_type {
                ChunkType::Sqpk(pchunk) => {
                    match pchunk.operation {
                        SqpkOperation::AddData(add) => {
                            let filename: PathBuf = [
                                PathBuf::from(data_dir),
                                Self::dat_path(
                                    target_info
                                        .as_ref()
                                        .ok_or(crate::Error::TargetInfoMissing)?, // TODO: give more information for this error
                                    add.main_id,
                                    add.sub_id,
                                    add.file_id,
                                ),
                            ]
                            .iter()
                            .collect();

                            fs::create_dir_all(filename.parent().ok_or(
                                crate::Error::InvalidFilename {
                                    path: filename.clone(),
                                },
                            )?)?;

                            let mut new_file = OpenOptions::new()
                                .write(true)
                                .create(true)
                                .truncate(false)
                                .open(filename)?;

                            new_file.seek(SeekFrom::Start(add.block_offset))?;

                            new_file.write_all(&add.block_data)?;

                            wipe(&new_file, add.block_delete_number as usize)?;
                        }
                        SqpkOperation::DeleteData(delete) => {
                            let filename: PathBuf = [
                                PathBuf::from(data_dir),
                                Self::dat_path(
                                    target_info
                                        .as_ref()
                                        .ok_or(crate::Error::TargetInfoMissing)?,
                                    delete.main_id,
                                    delete.sub_id,
                                    delete.file_id,
                                ),
                            ]
                            .iter()
                            .collect();

                            let new_file = OpenOptions::new()
                                .write(true)
                                .create(true)
                                .truncate(false)
                                .open(filename)?;

                            write_empty_file_block_at(
                                &new_file,
                                delete.block_offset,
                                delete.block_number as u64,
                            )?;
                        }
                        SqpkOperation::ExpandData(expand) => {
                            let filename: PathBuf = [
                                PathBuf::from(data_dir),
                                Self::dat_path(
                                    target_info
                                        .as_ref()
                                        .ok_or(crate::Error::TargetInfoMissing)?,
                                    expand.main_id,
                                    expand.sub_id,
                                    expand.file_id,
                                ),
                            ]
                            .iter()
                            .collect();

                            fs::create_dir_all(filename.parent().ok_or(
                                crate::Error::InvalidFilename {
                                    path: filename.clone(),
                                },
                            )?)?;

                            let new_file = OpenOptions::new()
                                .write(true)
                                .create(true)
                                .truncate(false)
                                .open(filename)?;

                            write_empty_file_block_at(
                                &new_file,
                                expand.block_offset,
                                expand.block_number as u64,
                            )?;
                        }
                        SqpkOperation::HeaderUpdate(header) => {
                            let file_path: PathBuf = [
                                PathBuf::from(data_dir),
                                match header.file_kind {
                                    TargetFileKind::Dat => Self::dat_path(
                                        target_info
                                            .as_ref()
                                            .ok_or(crate::Error::TargetInfoMissing)?,
                                        header.main_id,
                                        header.sub_id,
                                        header.file_id,
                                    ),
                                    TargetFileKind::Index => Self::index_path(
                                        target_info
                                            .as_ref()
                                            .ok_or(crate::Error::TargetInfoMissing)?,
                                        header.main_id,
                                        header.sub_id,
                                        header.file_id,
                                    ),
                                },
                            ]
                            .iter()
                            .collect();

                            fs::create_dir_all(file_path.parent().ok_or(
                                crate::Error::InvalidFilename {
                                    path: file_path.clone(),
                                },
                            )?)?;

                            let mut new_file = OpenOptions::new()
                                .write(true)
                                .create(true)
                                .truncate(false)
                                .open(file_path)?;

                            if header.header_kind != TargetHeaderKind::Version {
                                new_file.seek(SeekFrom::Start(1024))?;
                            }

                            new_file.write_all(&header.header_data)?;
                        }
                        SqpkOperation::FileOperation(fop) => {
                            let file_path: PathBuf = [data_dir, &fop.path].iter().collect();

                            let parent_directory =
                                file_path.parent().ok_or(crate::Error::InvalidFilename {
                                    path: file_path.clone(),
                                })?;

                            match fop.operation {
                                SqpkFileOperation::AddFile => {
                                    fs::create_dir_all(parent_directory)?;

                                    // now apply the file!
                                    let new_file = OpenOptions::new()
                                        .write(true)
                                        .create(true)
                                        .truncate(false)
                                        .open(&file_path);

                                    if let Ok(mut file) = new_file {
                                        if fop.offset == 0 {
                                            file.set_len(0)?;
                                        }

                                        file.seek(SeekFrom::Start(fop.offset))?;
                                        file.write_all(&fop.data)?;
                                    } else {
                                        // silently skip if it does not exist
                                    }
                                }
                                SqpkFileOperation::DeleteFile => {
                                    // it's okay to let this fail.
                                    let _ = std::fs::remove_file(file_path);
                                }
                                SqpkFileOperation::RemoveAll => {
                                    let path: PathBuf = [
                                        data_dir,
                                        "sqpack",
                                        &get_expansion_folder(fop.expansion_id),
                                    ]
                                    .iter()
                                    .collect();

                                    if fs::read_dir(&path).is_ok() {
                                        fs::remove_dir_all(&path)?;
                                    }
                                }
                                SqpkFileOperation::MakeDirTree => {
                                    fs::create_dir_all(parent_directory)?;
                                }
                            }
                        }
                        SqpkOperation::PatchInfo(_) => {
                            // Currently, there's nothing we need from PatchInfo. Intentional NOP.
                        }
                        SqpkOperation::TargetInfo(new_target_info) => {
                            target_info = Some(new_target_info);
                        }
                        SqpkOperation::Index(_) => {
                            // Currently, there's nothing we need from Index command. Intentional NOP.
                        }
                    }
                }
                ChunkType::FileHeader(_) => {
                    // Currently there's nothing very useful in the FileHeader, so it's an intentional NOP.
                }
                ChunkType::ApplyOption(_) => {
                    // Currently, IgnoreMissing and IgnoreOldMismatch is not used in XIVQuickLauncher either. This stays as an intentional NOP.
                }
                ChunkType::AddDirectory(add_dir) => {
                    if !add_dir.name.is_empty() {
                        std::fs::create_dir_all(
                            [data_dir, &add_dir.name].iter().collect::<PathBuf>(),
                        )?;
                    }
                }
                ChunkType::DeleteDirectory(remove_dir) => {
                    if !remove_dir.name.is_empty() {
                        // it's okay to let this be fallible
                        let _ = std::fs::remove_dir_all(
                            [data_dir, &remove_dir.name].iter().collect::<PathBuf>(),
                        );
                    }
                }
                ChunkType::Entry(entry) => {
                    let mut data = Vec::new();
                    for chunk in &entry.chunks {
                        match chunk.operation {
                            EntryOperation::Delete => {
                                if !entry.path.is_empty() {
                                    // it's okay to let this be fallible
                                    let _ = std::fs::remove_file(
                                        [data_dir, &entry.path].iter().collect::<PathBuf>(),
                                    );
                                }
                            }
                            _ => {
                                if !chunk.data.is_empty() {
                                    let mut chunk_data = match chunk.compression_mode {
                                        EntryCompressionMode::NoCompression => chunk.data.clone(),
                                        EntryCompressionMode::ZLib => {
                                            let decompressed_size =
                                                max(chunk.next_size, chunk.prev_size);
                                            let mut decompressed_data: Vec<u8> =
                                                vec![0; decompressed_size as usize];
                                            let (output, err) = decompress_slice(
                                                &mut decompressed_data,
                                                &chunk.data,
                                                InflateConfig::default(),
                                            );
                                            if err != ReturnCode::Ok {
                                                return Err(crate::Error::Zlib(err as i32));
                                            }
                                            output.to_vec()
                                        }
                                    };
                                    data.append(&mut chunk_data);
                                }
                            }
                        }
                    }

                    let filename: PathBuf = [data_dir, &entry.path].iter().collect();

                    // Sometimes, the patch asks for a directory it didn't make yet.
                    fs::create_dir_all(filename.parent().ok_or(
                        crate::Error::InvalidFilename {
                            path: filename.clone(),
                        },
                    )?)?;

                    std::fs::write(filename, data)?;
                }
                ChunkType::EndOfFile => {
                    return Ok(());
                }
            }

            // for 1.x patches, break at the last four bytes as they don't have an EOF marker
            if file.stream_position()? == file_length - 4 {
                return Ok(());
            }
        }
    }

    /// Creates a new ZiPatch describing the diff between `base_directory` and `new_directory`.
    pub fn create(
        platform: Platform,
        base_directory: &str,
        new_directory: &str,
    ) -> crate::Result<ByteBuffer> {
        let mut buffer = ByteBuffer::new();

        {
            let cursor = Cursor::new(&mut buffer);
            let mut writer = BufWriter::new(cursor);

            let header = PatchHeader {};
            header.write(&mut writer)?;

            let base_files = crate::patch::recurse(base_directory);
            let new_files = crate::patch::recurse(new_directory);

            // A set of files not present in base, but in new (aka added files)
            let added_files: Vec<&PathBuf> = new_files
                .iter()
                .filter(|item| {
                    let metadata = fs::metadata(item).unwrap();
                    !base_files.contains(item) && metadata.len() > 0 // TODO: we filter out zero byte files here, but does SqEx do that?
                })
                .collect();

            // A set of files not present in the new directory, that used to be in base (aka removedf iles)
            let removed_files: Vec<&PathBuf> = base_files
                .iter()
                .filter(|item| !new_files.contains(item))
                .collect();

            // Process added files
            for file in added_files {
                let file_data = read(file.to_str().unwrap()).unwrap();
                let relative_path = file
                    .strip_prefix(new_directory)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .to_string();

                let add_file_chunk = PatchChunk {
                    size: 0,
                    chunk_type: ChunkType::Sqpk(SqpkChunk {
                        size: 0,
                        operation: SqpkOperation::FileOperation(SqpkFileOperationData {
                            operation: SqpkFileOperation::AddFile,
                            offset: 0,
                            file_size: file_data.len() as u64,
                            expansion_id: 0,
                            path: relative_path,
                            data: Vec::default(),
                        }),
                    }),
                    crc32: 0,
                };

                add_file_chunk.write(&mut writer)?;

                // reverse reading crc32
                writer.seek(SeekFrom::Current(-4))?;

                // add file data, dummy ver for now
                write_data_block_patch(&mut writer, platform.endianness(), file_data)?;

                // re-apply crc32
                writer.seek(SeekFrom::Current(4))?;
            }

            // Process deleted files
            for file in removed_files {
                let relative_path = file
                    .strip_prefix(base_directory)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .to_string();

                let remove_file_chunk = PatchChunk {
                    size: 0,
                    chunk_type: ChunkType::Sqpk(SqpkChunk {
                        size: 0,
                        operation: SqpkOperation::FileOperation(SqpkFileOperationData {
                            operation: SqpkFileOperation::DeleteFile,
                            offset: 0,
                            file_size: 0,
                            expansion_id: 0,
                            path: relative_path,
                            data: Vec::default(),
                        }),
                    }),
                    crc32: 0,
                };

                remove_file_chunk.write(&mut writer)?;
            }

            let eof_chunk = PatchChunk {
                size: 0,
                chunk_type: ChunkType::EndOfFile,
                crc32: 0,
            };
            eof_chunk.write(&mut writer)?;
        }

        Ok(buffer)
    }

    /// List all patch chunks (or "operations") in this ZiPatch file.
    pub fn list_operations(patch_path: &str) -> crate::Result<Self> {
        let mut file = File::open(patch_path)?;

        let file_length = file.metadata()?.len();

        PatchHeader::read(&mut file)?;

        let mut patch = Self { chunks: Vec::new() };

        loop {
            // for 1.x patches, break at the end because it doesn't have an EOF marker
            if file.stream_position()? == file_length {
                return Ok(patch);
            }

            patch.chunks.push(PatchChunk::read(&mut file)?);
            if let Some(chunk) = patch.chunks.last()
                && matches!(chunk.chunk_type, ChunkType::EndOfFile)
            {
                return Ok(patch);
            }

            // for 1.x patches, break at the last four bytes as they don't have an EOF marker
            if file.stream_position()? == file_length - 4 {
                return Ok(patch);
            }
        }
    }

    pub fn dat_path(
        target_info: &SqpkTargetInfo,
        main_id: u16,
        sub_id: u16,
        file_id: u32,
    ) -> PathBuf {
        let filename = format!(
            "{:02x}{:04x}.{}.dat{}",
            main_id,
            sub_id,
            target_info.platform.shortname(),
            file_id
        );
        let path: PathBuf = ["sqpack", &get_expansion_folder_sub(sub_id), &filename]
            .iter()
            .collect();

        path
    }

    pub fn index_path(
        target_info: &SqpkTargetInfo,
        main_id: u16,
        sub_id: u16,
        file_id: u32,
    ) -> PathBuf {
        let mut filename = format!(
            "{:02x}{:04x}.{}.index",
            main_id,
            sub_id,
            target_info.platform.shortname()
        );

        // index files have no special ending if it's file_id == 0
        if file_id != 0 {
            filename += &*format!("{}", file_id);
        }

        let path: PathBuf = ["sqpack", &get_expansion_folder_sub(sub_id), &filename]
            .iter()
            .collect();

        path
    }
}

// Note that these only deal with fake patch data. To test retail patches, see tests/patching_test.rs
#[cfg(test)]
mod tests {
    use std::fs::{read, write};
    use std::path::PathBuf;

    use super::*;

    // Prepares a temporary data directory to use
    fn prepare_data_dir(name: &str) -> String {
        let mut dir = std::env::temp_dir();
        dir.push(format!("physis-patch-tests-{name}"));
        if dir.exists() {
            fs::remove_dir_all(&dir).unwrap();
        }

        fs::create_dir_all(&dir).unwrap();

        dir.to_str().unwrap().to_string()
    }

    #[test]
    fn test_invalid() {
        let mut d = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        d.push("resources/tests");
        d.push("random");

        let data_dir = prepare_data_dir("test-invalid");

        write(data_dir.clone() + "/test.patch", read(d).unwrap()).unwrap();

        // Feeding it invalid data should not panic
        let Err(crate::Error::Binrw(binrw::Error::AssertFail { .. })) =
            ZiPatch::apply(&data_dir.clone(), &(data_dir + "/test.patch"))
        else {
            panic!("Expecting a parse error!");
        };
    }

    #[test]
    fn test_add_file_op() {
        let mut d = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        d.push("resources/tests");
        d.push("random");

        let data_dir = prepare_data_dir("test-add-file-op");

        let mut resources_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        resources_dir.push("resources/tests");

        // Let's create a patch that re-creates the resources dir into our data directory
        let patch =
            ZiPatch::create(Platform::Win32, &data_dir, resources_dir.to_str().unwrap()).unwrap();

        write(data_dir.clone() + "/test.patch", &patch).unwrap();

        ZiPatch::apply(&data_dir.clone(), &(data_dir.clone() + "/test.patch")).unwrap();

        fs::remove_file(data_dir.clone() + "/test.patch").unwrap();

        let old_files = recurse(&resources_dir);
        let new_files = recurse(&data_dir);

        let mut old_relative_files: Vec<&Path> = old_files
            .iter()
            .filter(|item| {
                let metadata = fs::metadata(item).unwrap();
                metadata.len() > 0 // filter out zero byte files because ZiPatch::create does
            })
            .map(|x| x.strip_prefix(&resources_dir).unwrap())
            .collect();
        let mut new_relative_files: Vec<&Path> = new_files
            .iter()
            .map(|x| x.strip_prefix(&data_dir).unwrap())
            .collect();

        old_relative_files.sort();
        new_relative_files.sort();

        assert_eq!(old_relative_files, new_relative_files);
    }
}
