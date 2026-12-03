// SPDX-FileCopyrightText: 2024 Joshua Goins <josh@redstrate.com>
// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(unused)]

use std::default;
use std::io::{Cursor, SeekFrom};

use crate::common::Platform;
use crate::common_file_operations::{
    read_bool_from, read_half2, read_half4, read_string, read_string_until_nul, write_half2,
    write_half4, write_string,
};
use crate::{ByteBuffer, ByteSpan, ReadableFile, WritableFile};
use binrw::{BinRead, BinResult, BinWrite, VecArgs};
use binrw::{BinReaderExt, binrw};
use half::f16;

#[binrw]
#[derive(Debug, Clone)]
struct AvfxBlock<T: BinRead + BinWrite + std::fmt::Debug>
where
    T: for<'a> BinRead<Args<'a> = ()>,
    T: for<'a> BinWrite<Args<'a> = ()>,
{
    #[br(count = 4)]
    #[bw(pad_size_to = 4)]
    #[bw(map = write_string)]
    #[br(map = read_string)]
    name: String,
    #[br(map = |x: u32| x.div_ceil(4) * 4)] // Align to 4 byte boundary
    size: u32,
    data: T,
}

#[binrw::parser(reader, endian)]
fn read_block<T>(magic: &str) -> BinResult<T>
where
    T: for<'a> BinRead<Args<'a> = ()> + std::fmt::Debug + Default,
    T: for<'a> BinWrite<Args<'a> = ()> + std::fmt::Debug,
{
    let old_position = reader.stream_position()?;
    let block: AvfxBlock<T> = reader.read_type(endian)?;
    if block.name != magic.chars().rev().collect::<String>() {
        // Skip silently so optional blocks can be passed
        reader.seek(SeekFrom::Start(old_position))?;
        return Ok(Default::default());
    }
    // TODO: check size

    Ok(block.data)
}

#[binrw::parser(reader, endian)]
fn read_bool_block(magic: &str) -> BinResult<bool> {
    Ok(read_block::<u32, __BinrwGeneratedStreamT>(reader, endian, (magic,))? == 1)
}

#[binrw]
#[br(import(magic: &str))]
#[derive(Debug, Clone)]
struct PlaceholderBlock {
    #[br(count = 4)]
    #[bw(pad_size_to = 4)]
    #[bw(map = write_string)]
    #[br(map = read_string)]
    name: String,
    #[br(map = |x: u32| x.div_ceil(4) * 4)] // Align to 4 byte boundary
    size: u32,
    #[br(pad_size_to = size)]
    #[bw(pad_size_to = *size)]
    #[br(count = size)]
    data: Vec<u8>,
}

// FIXME: these are flags maybe? VFXEditor has them marked as such
#[binrw]
#[brw(repr = u32)]
#[repr(u32)]
#[derive(Debug, Clone, Default)]
pub enum DrawLayer {
    #[default]
    Screen = 0,
    BaseUpper = 1,
    Base = 2,
    BaseLower = 3,
    InWater = 4,
    BeforeCloud = 5,
    BehindCloud = 6,
    BeforeSky = 7,
    PostUI = 8,
    PrevUI = 9,
    FitWater = 10,
    Max = 11,
}

#[binrw]
#[brw(repr = u32)]
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum DirectionalLightSource {
    #[default]
    None = 0,
    InLocal = 1,
    InGame = 2,
    Max = 3,
}

#[binrw]
#[brw(repr = u32)]
#[repr(u32)]
#[derive(Debug, Clone, Default)]
pub enum DrawOrder {
    #[default]
    Default = 0,
    Reverse = 1,
    Depth = 2,
    Max = 3,
}

#[binrw]
#[brw(repr = u32)]
#[repr(u32)]
#[derive(Debug, Clone)]
pub enum PointLightSource {
    Default = 0,
    Reverse = 1,
    Depth = 2,
    Max = 3,
}

#[binrw]
#[derive(Debug, Clone, Default)]
pub struct EmitVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [u8; 4], // TODO: parse correctly
}

#[binrw]
#[repr(C)]
#[derive(Debug, Clone, Default)]
pub struct DrawVertex {
    #[br(map = read_half4)]
    #[bw(map = write_half4)]
    pub position: [f32; 4],
    #[br(map = |x: [u8; 4]| [x[0] as f32 - 128.0, x[1] as f32 - 128.0, x[2] as f32 - 128.0, x[3] as f32 - 128.0])]
    pub normal: [f32; 4],
    #[br(map = |x: [u8; 4]| [x[0] as f32 - 128.0, x[1] as f32 - 128.0, x[2] as f32 - 128.0, x[3] as f32 - 128.0])]
    pub tangent: [f32; 4],
    pub color: [u8; 4],
    #[br(map = read_half2)]
    #[bw(map = write_half2)]
    pub uv1: [f32; 2],
    #[br(map = read_half2)]
    #[bw(map = write_half2)]
    pub uv2: [f32; 2],
    #[br(map = read_half2)]
    #[bw(map = write_half2)]
    pub uv3: [f32; 2],
    #[br(map = read_half2)]
    #[bw(map = write_half2)]
    pub uv4: [f32; 2],
}

impl DrawVertex {
    const SIZE: usize = 36; // Serialized size
}

#[binrw]
#[derive(Debug, Clone, Default)]
pub struct DrawTriangle {
    pub indices: [u16; 3],
}

/// A model inside a [Avfx].
#[binrw]
#[derive(Debug, Clone)]
pub struct AvfxDrawModel {
    #[br(parse_with = read_block_sized_array, args("VNum", std::mem::size_of::<u16>()))]
    pub vertex_numbers: Vec<u16>,
    #[br(parse_with = read_block_sized_array, args("VEmt", std::mem::size_of::<EmitVertex>()))]
    pub emit_vertices: Vec<EmitVertex>,
    #[br(parse_with = read_block_sized_array, args("VDrw", DrawVertex::SIZE))]
    pub vertices: Vec<DrawVertex>,
    #[br(parse_with = read_block_sized_array, args("VIdx", std::mem::size_of::<DrawTriangle>()))]
    pub triangles: Vec<DrawTriangle>,
}

#[binrw::parser(reader, endian)]
fn read_block_sized_array<T>(magic: &str, size: usize) -> BinResult<Vec<T>>
where
    T: for<'a> BinRead<Args<'a> = ()> + std::fmt::Debug + 'static,
{
    let old_position = reader.stream_position()?;
    let Ok(block): BinResult<PlaceholderBlock> = reader.read_type_args(endian, (magic,)) else {
        // We want to be fallible here *on purpose* because we could be expecting a block here but actually hit EOF.
        return Ok(Default::default());
    };
    if block.name != magic.chars().rev().collect::<String>() {
        // Skip silently so optional blocks can be passed
        reader.seek(SeekFrom::Start(old_position))?;
        return Ok(Default::default());
    }
    // TODO: check size

    let count = block.data.len() / size;
    let mut array_cursor = Cursor::new(block.data);
    array_cursor.read_type_args(endian, VecArgs::builder().count(count).finalize())
}

/// A texture inside a [Avfx].
#[binrw]
#[derive(Debug, Clone)]
pub struct AvfxTexture {
    #[br(parse_with = read_string_until_nul)]
    #[bw(ignore)] // TODO: stub
    pub path: String,
}

/// Animated VFX file, usually with the `.avfx` file extension.
///
/// This is used for the animated VFX effects in-game.
#[binrw]
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Avfx {
    #[br(parse_with = read_block, args("Ver"))]
    version: u32,

    #[br(parse_with = read_bool_block, args("bDFP"))]
    #[bw(ignore)] // TODO
    is_delay_fast_particle: bool,
    #[br(parse_with = read_bool_block, args("bFG"))]
    #[bw(ignore)] // TODO
    is_fit_ground: bool,
    #[br(parse_with = read_bool_block, args("bTS"))]
    #[bw(ignore)] // TODO
    is_transform_skip: bool,
    #[br(parse_with = read_bool_block, args("bASH"))]
    #[bw(ignore)] // TODO
    is_all_stop_on_hide: bool,
    #[br(parse_with = read_bool_block, args("bCBC"))]
    #[bw(ignore)] // TODO
    can_be_clipped_out: bool,

    #[br(parse_with = read_bool_block, args("bCul"))]
    #[bw(ignore)] // TODO
    clip_box_enabled: bool,
    #[br(parse_with = read_block, args("CBPx"))]
    clip_box_x: f32,
    #[br(parse_with = read_block, args("CBPy"))]
    clip_box_y: f32,
    #[br(parse_with = read_block, args("CBPz"))]
    clip_box_z: f32,
    #[br(parse_with = read_block, args("CBSx"))]
    clip_box_size_x: f32,
    #[br(parse_with = read_block, args("CBSy"))]
    clip_box_size_y: f32,
    #[br(parse_with = read_block, args("CBSz"))]
    clip_box_size_z: f32,

    #[br(parse_with = read_block, args("ZBMs"))]
    bias_z_max_scale: f32,
    #[br(parse_with = read_block, args("ZBMd"))]
    bias_z_max_distance: f32,

    #[br(parse_with = read_bool_block, args("bCmS"))]
    #[bw(ignore)] // TODO
    is_camera_space: bool,
    #[bw(ignore)]
    #[br(parse_with = read_bool_block, args("bFEL"))]
    is_full_env_light: bool,
    #[br(parse_with = read_bool_block, args("bOSE"))]
    #[bw(ignore)]
    ose: bool,
    #[br(parse_with = read_bool_block, args("bOSt"))]
    #[bw(ignore)]
    clip_own_setting: bool,

    #[br(if(clip_own_setting), parse_with = read_block, args("NCB"))]
    near_clip_begin: f32,
    #[br(if(clip_own_setting), parse_with = read_block, args("NCE"))]
    near_clip_end: f32,
    #[br(if(clip_own_setting), parse_with = read_block, args("FCB"))]
    far_clip_begin: f32,
    #[br(if(clip_own_setting), parse_with = read_block, args("FCE"))]
    far_clip_end: f32,

    #[br(parse_with = read_block, args("SPFR"))]
    soft_particle_fade_range: f32,
    #[br(parse_with = read_block, args("SKO"))]
    soft_key_offset: f32,

    #[br(parse_with = read_block, args("DwLy"))]
    draw_layer: DrawLayer,
    #[br(parse_with = read_block, args("DwOT"))]
    draw_order: DrawOrder,

    #[br(parse_with = read_block, args("DLST"))]
    directional_light_source: DirectionalLightSource,
    #[br(parse_with = read_block, args("PL1S"))]
    point_light1: DirectionalLightSource,
    #[br(parse_with = read_block, args("PL2S"))]
    point_light2: DirectionalLightSource,

    #[br(parse_with = read_block, args("RvPx"))]
    revised_values_position_x: f32,
    #[br(parse_with = read_block, args("RvPy"))]
    revised_values_position_y: f32,
    #[br(parse_with = read_block, args("RvPz"))]
    revised_values_position_z: f32,
    #[br(parse_with = read_block, args("RvRx"))]
    revised_values_rotation_x: f32,
    #[br(parse_with = read_block, args("RvRy"))]
    revised_values_rotation_y: f32,
    #[br(parse_with = read_block, args("RvRz"))]
    revised_values_rotation_z: f32,
    #[br(parse_with = read_block, args("RvSx"))]
    revised_values_scale_x: f32,
    #[br(parse_with = read_block, args("RvSy"))]
    revised_values_scale_y: f32,
    #[br(parse_with = read_block, args("RvSz"))]
    revised_values_scale_z: f32,
    #[br(parse_with = read_block, args("RvR"))]
    revised_values_red: f32,
    #[br(parse_with = read_block, args("RvG"))]
    revised_values_green: f32,
    #[br(parse_with = read_block, args("RvB"))]
    revised_values_blue: f32,

    #[br(parse_with = read_bool_block, args("AFXe"))]
    #[bw(ignore)] // TODO
    fade_enabled_x: bool,
    #[br(parse_with = read_block, args("AFXi"))]
    fade_inner_x: f32,
    #[br(parse_with = read_block, args("AFXo"))]
    fade_outer_x: f32,

    #[br(parse_with = read_bool_block, args("AFYe"))]
    #[bw(ignore)] // TODO
    fade_enabled_y: bool,
    #[br(parse_with = read_block, args("AFYi"))]
    fade_inner_y: f32,
    #[br(parse_with = read_block, args("AFYo"))]
    fade_outer_y: f32,

    #[br(parse_with = read_bool_block, args("AFZe"))]
    #[bw(ignore)] // TODO
    fade_enabled_z: bool,
    #[br(parse_with = read_block, args("AFZi"))]
    fade_inner_z: f32,
    #[br(parse_with = read_block, args("AFZo"))]
    fade_outer_z: f32,

    #[br(parse_with = read_bool_block, args("bGFE"))]
    #[bw(ignore)] // TODO
    global_fog_enabled: bool,
    #[br(parse_with = read_block, args("GFIM"))]
    global_fog_influence: f32,

    #[br(parse_with = read_bool_block, args("bLTS"))]
    #[bw(ignore)]
    lts_enabled: bool,
    #[br(parse_with = read_bool_block, args("bAGS"))]
    #[bw(ignore)]
    ags_enabled: bool,

    // Dawntrail-specific?
    #[br(parse_with = read_block, args("APri"))]
    apri: u32,
    #[br(parse_with = read_block, args("DPri"))]
    dpri: u32,
    // #[br(parse_with = read_bool_block, args("bSAB"))]
    // #[bw(ignore)]
    // sab_enabled: bool,
    // #[br(parse_with = read_bool_block, args("bSBV"))]
    // #[bw(ignore)]
    // sbv_enabled: bool,
    // #[br(parse_with = read_block, args("SBVa"))]
    // sbva: f32,
    // #[br(parse_with = read_bool_block, args("bSSV"))]
    // #[bw(ignore)]
    // ssv_enabled: bool,
    // #[br(parse_with = read_block, args("SSVa"))]
    // ssva: f32,
    // #[br(parse_with = read_block, args("SPHP"))]
    // sshp: u32,
    #[br(parse_with = read_block, args("ScCn"))]
    scheduler_count: u32,
    #[br(parse_with = read_block, args("TlCn"))]
    timeline_count: u32,
    #[br(parse_with = read_block, args("EmCn"))]
    emitter_count: u32,
    #[br(parse_with = read_block, args("PrCn"))]
    particle_count: u32,
    #[br(parse_with = read_block, args("EfCn"))]
    effector_count: u32,
    #[br(parse_with = read_block, args("BdCn"))]
    binder_count: u32,
    #[br(parse_with = read_block, args("TxCn"))]
    texture_count: u32,
    #[br(parse_with = read_block, args("MdCn"))]
    model_count: u32,

    #[br(args { inner: ("Schd",) }, count = scheduler_count)]
    schedulers: Vec<PlaceholderBlock>,
    #[br(args { inner: ("TmLn",) }, count = timeline_count)]
    timelines: Vec<PlaceholderBlock>,
    #[br(args { inner: ("Emit",) }, count = emitter_count)]
    emitters: Vec<PlaceholderBlock>,
    #[br(args { inner: ("Ptcl",) }, count = particle_count)]
    particles: Vec<PlaceholderBlock>,
    #[br(args { inner: ("Bind",) }, count = binder_count)]
    binders: Vec<PlaceholderBlock>,
    #[br(args { inner: ("Efct",) }, count = effector_count)]
    effectors: Vec<PlaceholderBlock>,
    /// The textures contained within this file.
    #[br(parse_with = read_block_array, args("Tex", texture_count))]
    pub textures: Vec<AvfxTexture>,
    /// The models contained within this file.
    #[br(parse_with = read_block_array, args("Modl", model_count))]
    pub models: Vec<AvfxDrawModel>,
}

#[binrw::parser(reader, endian)]
fn read_block_pair_array<T, E>(magic: &str, count: u32) -> BinResult<Vec<(T, E)>>
where
    T: for<'a> BinRead<Args<'a> = ()> + std::fmt::Debug + 'static,
    E: for<'a> BinRead<Args<'a> = ()> + std::fmt::Debug + 'static,
{
    let mut res = Vec::new();
    for _ in 0..count / 2 {
        let block: PlaceholderBlock = reader.read_type_args(endian, (magic,))?;
        if block.name != magic.chars().rev().collect::<String>() {
            return Err(binrw::Error::BadMagic {
                pos: reader.stream_position()?,
                found: Box::new(block.name),
            });
        }

        let mut array_cursor = Cursor::new(block.data);
        let first = array_cursor.read_type(endian)?;

        let block: PlaceholderBlock = reader.read_type_args(endian, (magic,))?;
        if block.name != magic.chars().rev().collect::<String>() {
            return Err(binrw::Error::BadMagic {
                pos: reader.stream_position()?,
                found: Box::new(block.name),
            });
        }

        let mut array_cursor = Cursor::new(block.data);
        let second = array_cursor.read_type(endian)?;

        res.push((first, second));
    }
    Ok(res)
}

#[binrw::parser(reader, endian)]
fn read_block_array<T>(magic: &str, count: u32) -> BinResult<Vec<T>>
where
    T: for<'a> BinRead<Args<'a> = ()> + std::fmt::Debug + 'static,
{
    let mut res = Vec::new();
    for _ in 0..count {
        let block: PlaceholderBlock = reader.read_type_args(endian, (magic,))?;
        if block.name != magic.chars().rev().collect::<String>() {
            return Err(binrw::Error::BadMagic {
                pos: reader.stream_position()?,
                found: Box::new(block.name),
            });
        }

        let mut array_cursor = Cursor::new(block.data);
        res.push(array_cursor.read_type(endian)?)
    }
    Ok(res)
}

impl ReadableFile for Avfx {
    fn from_existing(platform: Platform, buffer: ByteSpan) -> crate::Result<Self> {
        let mut cursor = Cursor::new(buffer);
        let header = AvfxBlock::<Self>::read_options(&mut cursor, platform.endianness(), ())?;
        Ok(header.data)
    }
}

impl WritableFile for Avfx {
    fn write_to_buffer(&self, platform: Platform) -> crate::Result<ByteBuffer> {
        let mut buffer = ByteBuffer::new();

        {
            let mut cursor = Cursor::new(&mut buffer);
            let block = AvfxBlock::<Avfx> {
                name: String::default(), // TODO: placeholder
                size: 0,
                data: self.clone(),
            };
            block.write_options(&mut cursor, platform.endianness(), ())?;
        }

        Ok(buffer)
    }
}

#[cfg(test)]
mod tests {
    use crate::pass_random_invalid;

    use super::*;

    #[test]
    fn test_invalid() {
        pass_random_invalid::<Avfx>();
    }
}
