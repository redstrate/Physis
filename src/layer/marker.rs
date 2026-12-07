// SPDX-FileCopyrightText: 2025 Joshua Goins <josh@redstrate.com>
// SPDX-License-Identifier: GPL-3.0-or-later

use binrw::binrw;

use crate::{
    common_file_operations::{read_bool_from, write_bool_as},
    string_heap::{HeapPointer, HeapString, StringHeap},
};

#[binrw]
#[repr(i32)]
#[brw(repr = i32)]
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub enum PositionMarkerType {
    /// Usually in LVD_zone_01, it might represent a useful starting point in the zone.
    #[default]
    ZonePop = 1,
    /// Represents a location to jump to, presumably with a debug tool. Comment contains the name of said location.
    Jump = 2,
    /// Seen in layers such as "navimesh_point" and "Navi_Marker".
    Navimesh = 3,
}

/// Debug information.
///
/// This is stripped out of retail data, and is not used by the client.
#[binrw]
#[derive(Debug, PartialEq, Clone, Default)]
#[br(import(string_heap: &StringHeap, heap_pointer: HeapPointer))]
#[bw(import(string_heap: &mut StringHeap, heap_pointer: HeapPointer))]
pub struct PositionMarkerInstanceObject {
    /// What this marker is supposed to represent.
    pub position_marker_type: PositionMarkerType,
    /// Contains the Japanese comment. Can be empty.
    #[brw(args(heap_pointer, string_heap))]
    pub comment_japanese: HeapString,
    /// Contains the English comment. Can be empty.
    #[brw(args(heap_pointer, string_heap))]
    pub comment_english: HeapString,
}

#[binrw]
#[brw(repr = u32)]
#[repr(u32)]
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub enum ChairType {
    #[default]
    Chair = 0,
    Bed = 1,
}

/// Marker used to determine where a character to sit or lay down.
#[binrw]
#[derive(Debug, PartialEq, Clone, Default)]
pub struct ChairMarkerInstanceObject {
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    pub left_enable: bool,
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    pub right_enable: bool,
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    #[brw(pad_after = 1)] // padding, not read
    pub back_enable: bool,
    pub chair_type: ChairType,
}

/// Unknown object.
#[binrw]
#[derive(Debug, PartialEq, Clone, Default)]
pub struct QuestMarkerInstanceObject {
    unk1: u32,
    unk2: u32,
}

#[binrw]
#[brw(repr = i32)]
#[repr(i32)]
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub enum TargetMarkerType {
    #[default]
    UiTarget = 0,
    UiNameplate = 1,
    LookAt = 2,
    BodyDyn = 3,
    Root = 4,
    Unk1 = 5, // Seen in bg/ex5/02_ykt_y6/twn/y6t1/level/planevent.lgb
    Unk2 = 6, // Seen in bg/ex5/02_ykt_y6/twn/y6t1/level/planevent.lgb
}

/// Unknown object.
#[binrw]
#[derive(Debug, PartialEq, Clone, Default)]
pub struct TargetMarkerInstanceObject {
    #[brw(pad_before = 4)] // not read?
    pub target_marker_type: TargetMarkerType,
}
