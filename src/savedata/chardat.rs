// SPDX-FileCopyrightText: 2023 Joshua Goins <josh@redstrate.com>
// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(unused_variables)] // shut up a nonsensical error in binrw for checksum

use std::io::{BufWriter, Cursor};

use crate::common_file_operations::{read_bool_from, read_string, write_bool_as, write_string};
use crate::{ByteBuffer, ByteSpan, Platform, ReadableFile, WritableFile};
use binrw::binrw;
use binrw::{BinRead, BinWrite};

use crate::race::{Gender, Race, Tribe};

/// Data starting in A Realm Reborn.
#[binrw]
#[br(little)]
#[repr(C)]
#[derive(Clone, Debug)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Deserialize, serde_derive::Serialize)
)]
pub struct ARealmRebornCustomizeData {
    /// The race of the character.
    pub race: Race,

    /// The gender of the character.
    pub gender: Gender,

    /// The age of the character. Normal = 1, Old = 3, Young = 4.
    pub age: u8,

    /// The height of the character from 0 to 100.
    pub height: u8,

    /// The character's tribe.
    pub tribe: Tribe,

    /// The character's selected face.
    pub face: u8,

    /// The character's selected hair.
    pub hair: u8,

    /// If hair highlights are enabled for this character.
    #[br(map = read_bool_from::<u8>)]
    #[bw(map = write_bool_as::<u8>)]
    pub enable_highlights: bool,

    /// The character's skin tone.
    pub skin_tone: u8,

    /// The character's right eye color.
    pub right_eye_color: u8,

    /// The character's hair color.
    pub hair_tone: u8,

    /// The color of the hair highlights.
    pub highlights: u8,

    /// The selected facial features.
    pub facial_features: u8,

    /// The color of the character's facial features.'
    pub facial_feature_color: u8,

    /// The character's selected eyebrows.
    pub eyebrows: u8,

    /// The character's left eye color.
    pub left_eye_color: u8,

    /// The character's selected eyes.
    /// If the character has selected "Small Iris" then it adds 128 to this.
    pub eyes: u8,

    /// The character's selected nose.
    pub nose: u8,

    /// The character's selected jaw.
    pub jaw: u8,

    /// The character's selected mouth.
    pub mouth: u8,

    /// The character's selected pattern.
    pub lips_tone_fur_pattern: u8,

    /// Depending on the race, it's either the ear size, muscle size, or tail size.
    pub race_feature_size: u8,

    /// Depending on the race, it's the selected tail or ears.
    pub race_feature_type: u8,

    /// The size of the character's bust from 0 to 100.
    pub bust: u8,

    /// The character's choice of face paint.
    pub face_paint: u8,

    /// The color of the face paint.
    /// If the character has selected "Light" then it adds 128 to this.
    pub face_paint_color: u8,
}

impl Default for ARealmRebornCustomizeData {
    fn default() -> Self {
        Self {
            race: Race::Hyur,
            tribe: Tribe::Midlander,
            gender: Gender::Male,
            age: 1,
            height: 50,
            face: 1,
            hair: 1,
            enable_highlights: false,
            skin_tone: 1,
            right_eye_color: 1,
            hair_tone: 1,
            highlights: 1,
            facial_features: 0,
            facial_feature_color: 1,
            eyebrows: 1,
            left_eye_color: 1,
            eyes: 1,
            nose: 1,
            jaw: 1,
            mouth: 1,
            lips_tone_fur_pattern: 0,
            race_feature_size: 0,
            race_feature_type: 0,
            bust: 0,
            face_paint: 0,
            face_paint_color: 1,
        }
    }
}

const MAX_COMMENT_LENGTH: usize = 164;

/// Data starting in Evercold.
#[binrw]
#[br(little)]
#[repr(C)]
#[derive(Clone, Debug)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Deserialize, serde_derive::Serialize)
)]
pub struct EvercoldCustomizeData {
    /// The race of the character.
    pub race: Race,

    /// The gender of the character.
    pub gender: Gender,

    /// The age of the character. Normal = 1, Old = 3, Young = 4.
    pub age: u8,

    /// The height of the character from 0 to 100.
    pub height: u8,

    /// The character's tribe.
    pub tribe: Tribe,

    /// The character's selected face.
    pub face: u8,

    /// The character's selected hair.
    pub hair: u8,

    /// Seems unused.
    pub unk1: u8,

    /// The character's skin tone.
    pub skin_tone_red: u8,

    /// The character's right eye color.
    pub right_eye_color_red: u8,

    /// The character's hair color.
    pub hair_tone_red: u8,

    /// The color of the hair highlights.
    pub highlights_red: u8,

    /// The selected other features and tattoos.
    pub other_features_tattoos: u8,

    /// The color of the character's tattoos.
    pub tattoos_color: u8,

    /// The character's selected eyebrows.
    pub eyebrows: u8,

    /// Pupil size.
    pub pupil_size: u8,

    /// The character's selected eyes.
    /// If the character has selected "Small Iris" then it adds 128 to this.
    pub eyes: u8,

    /// The character's selected nose.
    pub nose: u8,

    /// The character's selected jaw.
    pub jaw: u8,

    /// The character's selected mouth.
    pub mouth: u8,

    /// The character's selected pattern.
    pub lips_tone_fur_pattern: u8,

    /// Depending on the race, it's either the ear size, muscle size, or tail size.
    pub race_feature_size: u8,

    /// Depending on the race, it's the selected tail or ears.
    pub race_feature_type: u8,

    /// The size of the character's bust.
    pub bust: u8,

    /// Adds 128 when reversed.
    pub face_paint_1: u8,

    /// Opacity of Face Paint 1.
    pub face_paint_1_opacity: u8,

    /// Color of Face Paint 1.
    pub face_paint1_color: u8,

    /// Green component of the hair color.
    pub hair_green: u8,

    /// Blue component of the hair color.
    pub hair_blue: u8,

    /// Green component of the hair highlight color.
    pub highlight_green: u8,

    /// Blue component of the hair highlight color.
    pub highlight_blue: u8,

    /// Eyelash color. If 255, then it matches the hair color.
    pub eyelash_color: u8,

    /// Eyebrowcolor. If 255, then it matches the hair color.
    pub eyebrow_color: u8,

    /// Eye highlights.
    pub eye_highlights: u8,

    /// Lip Opacity + Lip Gloss settings
    pub lip_opacity_gloss: u8,

    /// Lip contour.
    pub lip_contour: u8,

    /// Green component of the skin color.
    pub skin_green: u8,

    /// Blue component of the skin color.
    pub skin_blue: u8,

    /// Green component of the right eye color.
    pub right_eye_green: u8,

    /// Blue component of the right eye color.
    pub right_eye_blue: u8,

    /// Red component of the left eye color.
    pub left_eye_red: u8,

    /// Green component of the left eye color.
    pub left_eye_green: u8,

    /// Blue component of the left eye color.
    pub left_eye_blue: u8,

    /// Seems unused.
    pub unk5: [u8; 4],

    /// Opacity of Face Paint 2.
    pub face_paint_2_opacity: u8,

    /// Adds 128 when reversed.
    pub face_paint_2: u8,

    /// Color of Face Paint 2.
    pub face_paint_2_color: u8,

    /// Opacity of Face Paint 3.
    pub face_paint_3_opacity: u8,

    /// Adds 128 when reversed.
    pub face_paint_3: u8,

    /// Color of Face Paint 3.
    pub face_paint_3_color: u8,

    /// Not unused, something related to fac epaint.
    pub unk8: u8,

    /// Seems unused.
    pub unk9: [u8; 2],
}

/// Represents the different versions of character data.
#[binrw]
#[br(little)]
#[br(import(version: u32))]
#[derive(Debug)]
pub enum CharacterDataVersion {
    /// Data starting in Evercold.
    #[br(pre_assert(version >= 9))]
    Evercold(EvercoldCustomizeData),
    /// Data starting in A Realm Reborn.
    ARealmReborn(ARealmRebornCustomizeData),
}

/// Character data file, usually with the `.DAT` file extension.
///
/// This is used by the game's character creation system to save and load presets.
#[binrw]
#[br(little)]
#[brw(magic = 0x2013FF14u32)]
#[derive(Debug)]
pub struct CharacterData {
    /// The "version" of the game this was created with.
    /// Up until Evercold, this correlated to the expansion at the time, e.g. A Realm Reborn character will have a version of 1.
    pub version: u32,

    /// The checksum of the data fields.
    #[brw(pad_after = 4)]
    #[bw(calc = self.calc_checksum())]
    pub checksum: u32,

    /// The customize data.
    #[br(args(version,))]
    pub customize: CharacterDataVersion,

    /// The character's chosen voice.
    pub voice: u16,

    #[bw(if(*version == 9), calc = 0)]
    #[br(if(version == 9), temp)]
    _padding1: u16,

    /// The timestamp when the preset was created.
    /// This is a UTC time in seconds since the Unix epoch.
    pub timestamp: u32,

    /// User-set comment for this preset.
    #[br(count = MAX_COMMENT_LENGTH)]
    #[bw(pad_size_to = MAX_COMMENT_LENGTH)]
    #[br(map = read_string)]
    #[bw(map = write_string)]
    pub comment: String,
}

impl ReadableFile for CharacterData {
    fn from_existing(platform: Platform, buffer: ByteSpan) -> crate::Result<Self> {
        let mut cursor = Cursor::new(buffer);

        Ok(Self::read(&mut cursor)?)
    }
}

impl WritableFile for CharacterData {
    fn write_to_buffer(&self, platform: Platform) -> crate::Result<ByteBuffer> {
        let mut buffer = ByteBuffer::new();

        {
            let cursor = Cursor::new(&mut buffer);
            let mut writer = BufWriter::new(cursor);

            self.write_le(&mut writer)?;
        }

        Ok(buffer)
    }
}

impl CharacterData {
    fn calc_checksum(&self) -> u32 {
        let mut buffer = ByteBuffer::new();

        {
            let cursor = Cursor::new(&mut buffer);
            let mut writer = BufWriter::new(cursor);

            self.customize.write_le(&mut writer).unwrap();
            self.voice.write_le(&mut writer).unwrap();
        }

        if self.version >= 9 {
            // Version 9 has padding
            buffer.extend_from_slice(&[0u8; 2]);
        }

        // The checksum also considers the timestamp and the comment
        buffer.extend_from_slice(&self.timestamp.to_le_bytes());

        let mut comment = write_string(&self.comment);
        comment.resize(MAX_COMMENT_LENGTH, 0);
        buffer.extend_from_slice(&comment);

        let mut checksum: u32 = 0;
        for (i, byte) in buffer.iter().enumerate() {
            checksum ^= (*byte as u32) << (i % 24);
        }

        checksum
    }
}

#[cfg(test)]
mod tests {
    use std::fs::read;
    use std::path::PathBuf;

    use crate::pass_random_invalid;

    use super::*;

    #[test]
    fn test_invalid() {
        pass_random_invalid::<CharacterData>();
    }

    fn common_setup(name: &str) -> (CharacterData, Vec<u8>) {
        let mut d = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        d.push("resources/tests/chardat");
        d.push(name);

        (
            CharacterData::from_existing(Platform::Win32, &read(&d).unwrap()).unwrap(),
            read(d).unwrap(),
        )
    }

    #[test]
    fn read_arr() {
        let (chardat, chardat_bytes) = common_setup("arr.dat");

        assert_eq!(chardat.version, 1);

        let CharacterDataVersion::ARealmReborn(customize) = &chardat.customize else {
            panic!();
        };

        assert_eq!(customize.race, Race::Hyur);
        assert_eq!(customize.gender, Gender::Male);
        assert_eq!(customize.age, 1);
        assert_eq!(customize.height, 50);
        assert_eq!(customize.tribe, Tribe::Midlander);
        assert_eq!(customize.face, 5);
        assert_eq!(customize.hair, 1);
        assert!(!customize.enable_highlights);
        assert_eq!(customize.skin_tone, 2);
        assert_eq!(customize.right_eye_color, 37);
        assert_eq!(customize.hair_tone, 53);
        assert_eq!(customize.highlights, 0);
        assert_eq!(customize.facial_features, 2);
        assert_eq!(customize.facial_feature_color, 2);
        assert_eq!(customize.eyebrows, 0);
        assert_eq!(customize.left_eye_color, 37);
        assert_eq!(customize.eyes, 0);
        assert_eq!(customize.nose, 0);
        assert_eq!(customize.jaw, 0);
        assert_eq!(customize.mouth, 0);
        assert_eq!(customize.lips_tone_fur_pattern, 43);
        assert_eq!(customize.race_feature_size, 50);
        assert_eq!(customize.race_feature_type, 0);
        assert_eq!(customize.bust, 0);
        assert_eq!(customize.face_paint_color, 36);
        assert_eq!(customize.face_paint, 0);
        assert_eq!(chardat.voice, 1);
        assert_eq!(chardat.comment, "Custom Comment Text");
    }

    #[test]
    fn read_heavensward() {
        let (chardat, chardat_bytes) = common_setup("heavensward.dat");

        let CharacterDataVersion::ARealmReborn(customize) = &chardat.customize else {
            panic!();
        };

        assert_eq!(chardat.version, 2);
        assert_eq!(customize.race, Race::AuRa);
        assert_eq!(customize.gender, Gender::Female);
        assert_eq!(customize.age, 1);
        assert_eq!(customize.height, 50);
        assert_eq!(customize.tribe, Tribe::Xaela);
        assert_eq!(customize.face, 3);
        assert_eq!(customize.hair, 5);
        assert!(!customize.enable_highlights);
        assert_eq!(customize.skin_tone, 160);
        assert_eq!(customize.right_eye_color, 91);
        assert_eq!(customize.hair_tone, 159);
        assert_eq!(customize.highlights, 0);
        assert_eq!(customize.facial_features, 127);
        assert_eq!(customize.facial_feature_color, 99);
        assert_eq!(customize.eyebrows, 0);
        assert_eq!(customize.left_eye_color, 91);
        assert_eq!(customize.eyes, 0);
        assert_eq!(customize.nose, 0);
        assert_eq!(customize.jaw, 0);
        assert_eq!(customize.mouth, 0);
        assert_eq!(customize.lips_tone_fur_pattern, 0);
        assert_eq!(customize.race_feature_size, 50);
        assert_eq!(customize.race_feature_type, 1);
        assert_eq!(customize.bust, 25);
        assert_eq!(customize.face_paint_color, 0);
        assert_eq!(customize.face_paint, 0);
        assert_eq!(chardat.voice, 112);
        assert_eq!(chardat.comment, "Heavensward Comment Text");
    }

    #[test]
    fn read_stormblood() {
        let (chardat, chardat_bytes) = common_setup("stormblood.dat");

        let CharacterDataVersion::ARealmReborn(customize) = &chardat.customize else {
            panic!();
        };

        assert_eq!(chardat.version, 3);
        assert_eq!(customize.race, Race::Lalafell);
        assert_eq!(customize.gender, Gender::Male);
        assert_eq!(customize.age, 1);
        assert_eq!(customize.height, 50);
        assert_eq!(customize.tribe, Tribe::Plainsfolk);
        assert_eq!(customize.face, 1);
        assert_eq!(customize.hair, 8);
        assert!(!customize.enable_highlights);
        assert_eq!(customize.skin_tone, 25);
        assert_eq!(customize.right_eye_color, 11);
        assert_eq!(customize.hair_tone, 45);
        assert_eq!(customize.highlights, 0);
        assert_eq!(customize.facial_features, 0);
        assert_eq!(customize.facial_feature_color, 2);
        assert_eq!(customize.eyebrows, 0);
        assert_eq!(customize.left_eye_color, 11);
        assert_eq!(customize.eyes, 0);
        assert_eq!(customize.nose, 0);
        assert_eq!(customize.jaw, 0);
        assert_eq!(customize.mouth, 0);
        assert_eq!(customize.lips_tone_fur_pattern, 43);
        assert_eq!(customize.race_feature_size, 25);
        assert_eq!(customize.race_feature_type, 2);
        assert_eq!(customize.bust, 0);
        assert_eq!(customize.face_paint_color, 36);
        assert_eq!(customize.face_paint, 0);
        assert_eq!(chardat.voice, 19);
        assert_eq!(chardat.comment, "Stormblood Comment Text");
    }

    #[test]
    fn read_shadowbringers() {
        let (chardat, chardat_bytes) = common_setup("shadowbringers.dat");

        let CharacterDataVersion::ARealmReborn(customize) = &chardat.customize else {
            panic!();
        };

        assert_eq!(chardat.version, 4);
        assert_eq!(customize.race, Race::Viera);
        assert_eq!(customize.gender, Gender::Female);
        assert_eq!(customize.age, 1);
        assert_eq!(customize.height, 50);
        assert_eq!(customize.tribe, Tribe::Rava);
        assert_eq!(customize.face, 1);
        assert_eq!(customize.hair, 8);
        assert!(!customize.enable_highlights);
        assert_eq!(customize.skin_tone, 12);
        assert_eq!(customize.right_eye_color, 43);
        assert_eq!(customize.hair_tone, 53);
        assert_eq!(customize.highlights, 0);
        assert_eq!(customize.facial_features, 4);
        assert_eq!(customize.facial_feature_color, 0);
        assert_eq!(customize.eyebrows, 2);
        assert_eq!(customize.left_eye_color, 43);
        assert_eq!(customize.eyes, 131);
        assert_eq!(customize.nose, 2);
        assert_eq!(customize.jaw, 1);
        assert_eq!(customize.mouth, 131);
        assert_eq!(customize.lips_tone_fur_pattern, 171);
        assert_eq!(customize.race_feature_size, 50);
        assert_eq!(customize.race_feature_type, 2);
        assert_eq!(customize.bust, 100);
        assert_eq!(customize.face_paint_color, 131);
        assert_eq!(customize.face_paint, 3);
        assert_eq!(chardat.voice, 160);
        assert_eq!(chardat.comment, "Shadowbringers Comment Text");

        assert_eq!(
            *chardat_bytes,
            chardat.write_to_buffer(Platform::Win32).unwrap()
        );
    }

    #[test]
    fn read_evercold() {
        let (chardat, chardat_bytes) = common_setup("evercold.dat");

        let CharacterDataVersion::Evercold(customize) = &chardat.customize else {
            panic!();
        };

        assert_eq!(chardat.version, 9);
        assert_eq!(customize.race, Race::Viera);
        assert_eq!(customize.gender, Gender::Female);
        assert_eq!(customize.age, 1);
        assert_eq!(customize.height, 24);
        assert_eq!(customize.tribe, Tribe::Rava);
        assert_eq!(customize.face, 2);
        assert_eq!(customize.hair, 6);
        assert_eq!(customize.unk1, 0);
        assert_eq!(customize.skin_tone_red, 106);
        assert_eq!(customize.right_eye_color_red, 132);
        assert_eq!(customize.hair_tone_red, 130);
        assert_eq!(customize.highlights_red, 78);
        assert_eq!(customize.other_features_tattoos, 125);
        assert_eq!(customize.tattoos_color, 17);
        assert_eq!(customize.eyebrows, 4);
        assert_eq!(customize.pupil_size, 11);
        assert_eq!(customize.eyes, 3);
        assert_eq!(customize.nose, 4);
        assert_eq!(customize.jaw, 2);
        assert_eq!(customize.mouth, 131);
        assert_eq!(customize.lips_tone_fur_pattern, 30);
        assert_eq!(customize.race_feature_size, 44);
        assert_eq!(customize.race_feature_type, 2);
        assert_eq!(customize.bust, 55);
        assert_eq!(customize.face_paint_1, 6);
        assert_eq!(customize.face_paint_1_opacity, 3);
        assert_eq!(customize.face_paint1_color, 1);
        assert_eq!(customize.hair_green, 120);
        assert_eq!(customize.hair_blue, 30);
        assert_eq!(customize.highlight_green, 72);
        assert_eq!(customize.highlight_blue, 171);
        assert_eq!(customize.eyelash_color, 255);
        assert_eq!(customize.eyebrow_color, 193);
        assert_eq!(customize.eye_highlights, 2);
        assert_eq!(customize.lip_opacity_gloss, 35);
        assert_eq!(customize.skin_green, 121);
        assert_eq!(customize.skin_blue, 143);
        assert_eq!(customize.right_eye_green, 152);
        assert_eq!(customize.right_eye_blue, 176);
        assert_eq!(customize.left_eye_red, 132);
        assert_eq!(customize.left_eye_green, 152);
        assert_eq!(customize.left_eye_blue, 176);
        assert_eq!(customize.unk5, [0, 0, 0, 0,]);
        assert_eq!(customize.face_paint_2_opacity, 3);
        assert_eq!(customize.face_paint_2, 0);
        assert_eq!(customize.face_paint_2_color, 3);
        assert_eq!(customize.face_paint_3_opacity, 3);
        assert_eq!(customize.face_paint_3, 0);
        assert_eq!(customize.face_paint_3_color, 3);
        assert_eq!(customize.unk8, 3);
        assert_eq!(customize.unk9, [0, 0,]);

        assert_eq!(chardat.voice, 165);
        assert_eq!(chardat.comment, "Evercold Benchmark");

        assert_eq!(
            *chardat_bytes,
            chardat.write_to_buffer(Platform::Win32).unwrap()
        );
    }
}
