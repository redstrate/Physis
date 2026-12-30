// SPDX-FileCopyrightText: 2025 Joshua Goins <josh@redstrate.com>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::SeekFrom;

use binrw::binrw;

use crate::{
    common_file_operations::{read_bool_from, write_bool_as},
    layer::GameObjectInstanceObject,
};

/// Base struct for character objects.
#[binrw]
#[derive(Debug, PartialEq, Clone, Default)]
pub struct CharacterInstanceObject {
    /// GameObject base ID depends on what kind of character this is.
    pub parent_data: GameObjectInstanceObject,
    pub unk1: u32,
    pub unk2: u8,
    #[brw(pad_after = 2)] // not read, always zero
    pub unk3: u8,
    pub unk5: u32,
    pub unk6: u8,
    pub unk7: u8,
    #[brw(pad_after = 8)] // not read, always zero
    pub unk8: u16,
}

/// Event NPC object.
#[binrw]
#[derive(Debug, PartialEq, Clone, Default)]
pub struct EventNpcInstanceObject {
    /// Base ID refers to the ENpcBase/ENpcResident Excel sheets.
    pub parent_data: CharacterInstanceObject,
    /// Unknown purpose. Not always zero.
    pub unk1: u32,
    /// Sets `CharacterLayoutInstance.Unk78`. Not always zero.
    pub unk2: u32,
    /// Sets `EventNpcInstanceObject.Unk80`. Not always false.
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    pub unk3: bool,
    /// Sets `EventNpcInstanceObject.Unk81`. Not always false.
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    pub unk4: bool,
    /// Sets `EventNpcInstanceObject.Unk82`. Seems to be false everywhere.
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    #[brw(pad_after = 1)] // not read, always zero
    pub unk5: bool,
}

/// Battle NPC object.
///
/// This is stripped out of retail data, and is not used by the client.
#[binrw]
#[derive(Debug, PartialEq, Clone, Default)]
pub struct BattleNpcInstanceObject {
    /// Base ID refers to the BNpcBase Excel sheet.
    pub parent_data: CharacterInstanceObject,
    /// Index into the BNpcName Excel sheet.
    pub name_id: u32,
    /// Unknown purpose.
    pub drop_item: u32,
    /// Unknown purpose.
    pub sense_range_rate: f32,
    /// The level of this BNpc.
    pub level: u16,
    /// Unknown purpose, but probably hostility?
    pub active_type: u8,
    /// (Presumably) the respawn time in seconds.
    pub pop_interval: u8,
    /// Unknown purpose.
    pub pop_rate: u8,
    /// Unknown purpose.
    pub pop_event: u8,
    /// An arbitrary value that links BNpcs together in the same group.
    ///
    /// This link may not form depending on the power of the player's party)
    pub link_group: u8,
    /// An arbitrary value that links BNpcs together in the same family. Family links go in one direction, a link from parent->children.
    ///
    /// This link will always form.
    pub link_family: u8,
    /// How far link members can be apart.
    pub link_range: u8,
    /// Maximum number of BNpcs this will link to.
    pub max_link_members: u8,
    /// Unknown purpose.
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    pub nonpop_init_zone: bool,
    /// Only seen with the same value as nonpop.
    // 0 or 1
    pub invalid_repop: u8,
    /// Only has an effect when in a family.
    ///
    /// If true, this BNpc is considered the parent in their link family..
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    pub link_parent: bool,
    /// Unknown purpose, but guessing this means to take link information from here.
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    pub link_override: bool,
    /// If true and the player's party is too powerful, will force this BNpc to link with others. The direction goes from the BNpc with `force_link` false -> true.
    ///
    /// This only works if all the BNpcs in question (including this one) has a `link_group` of zero.
    /// Their compatibility is encoded in the LinkRace Excel sheet which comes from BNpcBase.
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    pub force_link: bool,
    /// Unknown purpose.
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    pub nonpop: bool,
    #[br(temp)]
    #[bw(calc = 48)]
    positions_offset: i32,
    #[br(temp)]
    #[bw(calc = positions.len() as i32)]
    positions_count: i32,
    /// Unknown purpose but usually 0.0.
    pub horizontal_pop_range: f32,
    /// Unknown purpose but usually 1.0
    pub vertical_pop_range: f32,
    #[br(temp)]
    #[bw(calc = 48)] // TODO: obviously wrong
    bnpc_base_data_offset: i32,
    /// Unknown purpose.
    pub repop_id: u8,
    /// Unknown purpose. Could possibly be an override for "Rank" from BNpcBase.
    pub bnpc_rank_id: u8,
    /// Unknown purpose.
    pub territory_range: u16,
    /// Reference to another instance object.
    pub bound_instance_id: u32,
    /// Unknown purpose, but probably related to FateRangeInstanceObject?.
    pub fate_layout_label_id: u32,
    /// Unknown purpose. TODO: could be behavior?
    pub normal_ai: u32,
    /// Reference to another instance object.
    pub server_path_id: u32,
    /// Unknown purpose.
    pub equipment_id: u32,
    /// Unknown purpose.
    pub customize_id: u32,
    /// Relative to the instance's position.
    #[br(restore_position, seek_before = SeekFrom::Current(positions_offset as i64 - 48), count = positions_count)]
    pub positions: Vec<[f32; 3]>,
    /// Extra data, can be shared with other instances theoretically.
    #[br(restore_position, seek_before = SeekFrom::Current(bnpc_base_data_offset as i64 - 152))]
    pub base_data: BNpcBaseData,
}

/// Extra data shared between `BattleNpcInstanceObject` instances.
#[binrw]
#[derive(Debug, PartialEq, Clone, Default)]
pub struct BNpcBaseData {
    pub unk1: u16,
    // 1, 2 or 3
    pub unk2: u8,
    // unused? always zero
    pub unk3: u8,
    pub unk4: u8,
    pub unk5: u8,
    /// Casted to uint and put into `CharacterLayoutInstance.Unk78`.
    pub unk7: u8,
    // Always seems to be zero?
    pub unk8: u8,
}
