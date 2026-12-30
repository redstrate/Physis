// SPDX-FileCopyrightText: 2025 Joshua Goins <josh@redstrate.com>
// SPDX-License-Identifier: GPL-3.0-or-later

use binrw::binrw;

use crate::{
    common_file_operations::write_bool_as,
    string_heap::{HeapPointer, HeapString, StringHeap},
};

use super::read_bool_from;

#[binrw]
#[brw(repr = i32)]
#[repr(i32)]
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub enum EnvSetShape {
    #[default]
    Ellipsoid = 1,
    Cuboid = 2,
    Cylinder = 3,
}

/// Unknown object.
#[binrw]
#[derive(Debug, PartialEq, Clone, Default)]
#[br(import(string_heap: &StringHeap, heap_pointer: HeapPointer))]
#[bw(import(string_heap: &mut StringHeap, heap_pointer: HeapPointer))]
pub struct EnvSpaceInstanceObject {
    #[brw(args(heap_pointer, string_heap))]
    pub asset_path: HeapString,
    /// Reference to another instance object.
    pub bound_instance_id: u32,
    pub shape: EnvSetShape,
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    pub is_env_map_shooting_point: bool,
    #[brw(pad_after = 2)] // padding
    pub priority: u8,
    pub effective_range: f32,
    pub interpolation_time: i32,
    pub reverb: f32,
    pub filter: f32,
    #[brw(args(heap_pointer, string_heap))]
    pub sound_asset_path: HeapString,
}

/// Unknown object.
#[binrw]
#[derive(Debug, PartialEq, Clone, Default)]
#[br(import(string_heap: &StringHeap, heap_pointer: HeapPointer))]
#[bw(import(string_heap: &mut StringHeap, heap_pointer: HeapPointer))]
pub struct EnvLocationObject {
    #[brw(args(heap_pointer, string_heap))]
    pub ambient_light_asset_path: HeapString,
    #[brw(args(heap_pointer, string_heap))]
    pub env_map_asset_path: HeapString,
    padding: [u8; 12],
    pub unk_offset: u32,
    pub unk_count: u32, // of 0x4c objects?
    padding2: [u8; 4],
}
