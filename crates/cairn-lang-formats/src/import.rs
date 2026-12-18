//! The library half of `cairn import`: a structure file decoded into the block grids it stores,
//! stamped with the shipped target they are written for, then transliterated into a `.crn` of
//! raw members (`spec/ecosystem-interop` "Reverse direction: the compiler transliterates, an LLM
//! lifts").

mod grid;
mod stamp;

use std::borrow::Cow;
use std::fmt;
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockState, Dims, PALETTE_CAPACITY};
use cairn_lang_core::transliterate::{
    AirChunk, BlockGrid, GridEntry, GridUnit, Stamp, TransliterateError, Transliteration,
    transliterate, unit_names,
};
use cairn_lang_core::voxel_diff::StructureBodies;
use thiserror::Error;

use crate::bedrock_structure::{BedrockVolume, McStructureReadError, read_mcstructure};
use crate::java_structure::{StructureReadError, read_structure};
use crate::litematic::{LitematicReadError, read_litematic};
use crate::registry::states::{MOST_COMBINATIONS, and_list};
use crate::registry::{
    BedrockForm, NoCanonicalSpelling, PackView, StateRefusal, StateValue, builtin_pack,
};
use crate::schem::{SchemReadError, read_schem};
use crate::volume::StoredBlockEntity;

pub(crate) use stamp::stamps_of_a_file_written_at;
pub use stamp::{ImportStamp, SavedVersion, StampFit, UnshippedVersion};

/// A structure file format an import reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportFormat {
    /// A Java structure file, `.nbt`.
    Nbt,
    /// A Litematica schematic, `.litematic`.
    Litematic,
    /// A Sponge Schematic, `.schem`.
    Schem,
    /// A Bedrock structure, `.mcstructure`.
    Mcstructure,
}

impl ImportFormat {
    /// Every format, in the order the CLI lists them.
    pub const ALL: [Self; 4] = [Self::Nbt, Self::Litematic, Self::Schem, Self::Mcstructure];

    /// The format `path`'s extension names, in any case.
    #[must_use]
    pub fn from_path(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|format| format.extension() == extension)
    }

    /// Every format's extension, as a refusal lists them: "`.nbt`, `.litematic`, `.schem` or
    /// `.mcstructure`".
    #[must_use]
    pub fn choices() -> String {
        let [rest @ .., last] = Self::ALL.map(|format| format!("`.{}`", format.extension()));
        format!("{} or {last}", rest.join(", "))
    }

    /// Why a path whose extension names no format may still hold a structure, when it may.
    #[must_use]
    pub fn unread_note(path: &Path) -> Option<&'static str> {
        let legacy = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("schematic"));
        legacy.then_some(
            "a `.schematic` stores the numeric block ids of the releases before 1.13, which this \
             version does not read; save it as a `.schem` from WorldEdit 7 or later and name that",
        )
    }

    /// The extension, without its dot.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Nbt => "nbt",
            Self::Litematic => "litematic",
            Self::Schem => "schem",
            Self::Mcstructure => "mcstructure",
        }
    }

    /// The edition whose blocks the format stores.
    #[must_use]
    pub fn edition(self) -> Edition {
        match self {
            Self::Nbt | Self::Litematic | Self::Schem => Edition::Java,
            Self::Mcstructure => Edition::Bedrock,
        }
    }

    /// The format as a sentence names it.
    fn label(self) -> &'static str {
        match self {
            Self::Nbt => "a Java structure file",
            Self::Litematic => "a Litematica schematic",
            Self::Schem => "a Sponge Schematic",
            Self::Mcstructure => "a Bedrock structure",
        }
    }
}

/// Something of the file a raw transliteration does not carry, which `cairn import` reports as
/// `W_SEMANTIC_LOSS`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticLoss {
    /// The body it concerns, `None` for the whole file.
    pub unit: Option<String>,
    /// What kind of thing is lost.
    pub kind: LossKind,
    /// What is lost, as a clause.
    pub what: String,
}

/// What a [`SemanticLoss`] says the raw members do not carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LossKind {
    /// The author's intent, which no raw member names.
    Intent,
    /// Block entity data, such as a chest's contents.
    BlockEntities,
    /// Entities.
    Entities,
    /// Structure voids, written as air in a body that is written.
    StructureVoids,
    /// The palettes of a `.nbt` past the first.
    ExtraPalettes,
    /// A body, or chunks of one, that hold no block other than `minecraft:air`, which are not
    /// written.
    AirOnly,
    /// A Bedrock block with no canonical state at the stamped target, written by its id alone.
    Unspelled,
    /// Water on Bedrock's second layer that the written block does not stand in.
    Dried,
    /// Water on Bedrock's second layer over a structure void.
    VoidWater,
    /// Water the written Bedrock block stands in that the file's second layer does not hold.
    Flooded,
    /// A block other than water on Bedrock's second layer.
    Layered,
    /// What a `.mcstructure`'s `block_position_data` holds other than block entity data.
    PositionData,
}

impl fmt::Display for SemanticLoss {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.unit {
            Some(unit) => write!(f, "`{unit}`: {}", self.what),
            None => f.write_str(&self.what),
        }
    }
}

/// A structure file as the block grids it stores, before anything is written.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedStructure {
    /// The file's format.
    pub format: ImportFormat,
    /// The file's name, as the written header cites it.
    pub file_name: String,
    /// The target its grids are written for.
    pub stamp: ImportStamp,
    /// One grid per body an import writes: a Litematica region each, else the one, but none that
    /// holds no block other than `minecraft:air`.
    pub units: Vec<GridUnit>,
    /// What of the file a raw transliteration does not carry, the loss of intent first, then each
    /// body's in the file's order, the bodies left out of `units` among them.
    pub losses: Vec<SemanticLoss>,
}

/// A decoded structure's bodies as the voxel diff compares them, which
/// [`DecodedStructure::compared_bodies`] gives.
#[derive(Debug, Clone)]
pub struct ComparedBodies<'a> {
    stem: &'a str,
    units: Cow<'a, [GridUnit]>,
}

impl ComparedBodies<'_> {
    /// The bodies, as [`compare`](cairn_lang_core::voxel_diff::compare) and
    /// [`diff`](cairn_lang_core::voxel_diff::diff) take them.
    #[must_use]
    pub fn as_bodies(&self) -> StructureBodies<'_> {
        StructureBodies {
            stem: self.stem,
            units: &self.units,
        }
    }
}

impl DecodedStructure {
    /// The grids as the voxel diff compares them, under the file's stem: on Java, each entry with
    /// the default state the stamped target gives its block, at which the game builds a property
    /// the file leaves out (`spec/ecosystem-interop` "Diffing a lift").
    #[must_use]
    pub fn compared_bodies(&self) -> ComparedBodies<'_> {
        let stem = stem(&self.file_name);
        if self.stamp.edition() == Edition::Bedrock {
            return ComparedBodies {
                stem,
                units: Cow::Borrowed(&self.units),
            };
        }
        let view = self.registry();
        let units = self
            .units
            .iter()
            .map(|unit| GridUnit {
                name: unit.name.clone(),
                grid: defaulted(&unit.grid, &view),
                corner: unit.corner,
                comment: unit.comment.clone(),
            })
            .collect();
        ComparedBodies {
            stem,
            units: Cow::Owned(units),
        }
    }

    /// The registry view of the stamped target, which checks the written blocks.
    #[must_use]
    pub fn registry(&self) -> PackView<'_> {
        builtin_pack(self.stamp.edition()).view(Some(self.stamp.mc_version()))
    }

    /// The comment lines the written source opens with: where it came from and why it is
    /// stamped as it is.
    #[must_use]
    pub fn header(&self) -> Vec<String> {
        vec![
            format!(
                "imported from `{}`, {} saved at {}",
                self.file_name,
                self.format.label(),
                self.stamp.saved_label()
            ),
            format!(
                "stamped {} {}: {}",
                self.stamp.edition(),
                self.stamp.mc_version(),
                self.stamp.reason()
            ),
            "raw transliteration: blocks and their regularity, not the author's intent \
             (W_SEMANTIC_LOSS)"
                .to_owned(),
        ]
    }
}

/// A structure file written as raw members.
#[derive(Debug, Clone, PartialEq)]
pub struct RawImport {
    /// The file as decoded.
    pub decoded: DecodedStructure,
    /// The written source, checked against the stamped target.
    pub transliteration: Transliteration,
}

/// Why a structure file has no raw import.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ImportError {
    /// The bytes are not a Java structure file this build reads.
    #[error("{0}")]
    Structure(#[from] StructureReadError),
    /// The bytes are not a `.litematic` this build reads.
    #[error("{0}")]
    Litematic(#[from] LitematicReadError),
    /// The bytes are not a `.schem` this build reads.
    #[error("{0}")]
    Schem(#[from] SchemReadError),
    /// The bytes are not a `.mcstructure` this build reads.
    #[error("{0}")]
    McStructure(#[from] McStructureReadError),
    /// A `.litematic` with no region, so nothing to write.
    #[error(
        "the schematic holds no region, so there is nothing to write. Fix: save it again with a \
         region around the blocks it should hold"
    )]
    NoRegions,
    /// A file whose every body holds no block other than `minecraft:air`, so nothing to write.
    #[error("{}", air_only(.bodies))]
    AirOnly {
        /// The bodies, in the file's order.
        bodies: Vec<String>,
    },
    /// A `.mcstructure` whose blocks take more palette entries than a block array holds once air
    /// and each block standing in water are told apart.
    #[error(
        "the structure's blocks, with air and each block standing in water told apart, take more \
         than the {limit} palette entries a block array holds. Fix: save it as smaller \
         structures",
        limit = PALETTE_CAPACITY
    )]
    GridPaletteTooLarge,
    /// A file saved past every shipped target.
    #[error(
        "the file was saved at {}, past every {} target this build ships (the newest is {}), so \
         no target can check its blocks. Fix: save it from {} or older, or import it with a \
         newer cairn",
        .0.saved, .0.edition, .0.newest, .0.newest
    )]
    Unshipped(UnshippedVersion),
    /// The grids have no transliteration.
    #[error("{0}")]
    Transliterate(#[from] TransliterateError),
}

/// Why a structure file on disk has no decoding.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum DecodeFileError {
    /// The path's extension names no format an import reads.
    #[error("{}", unknown_extension(.0))]
    UnknownExtension(PathBuf),
    /// The file cannot be opened.
    #[error("cannot read `{}`: {source}", .path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// Why it cannot be opened.
        source: io::Error,
    },
    /// The bytes have no decoding as the format the extension names.
    #[error("cannot read `{}` as {}: {source}", .path.display(), .format.label())]
    Decode {
        /// The file.
        path: PathBuf,
        /// The format its extension names.
        format: ImportFormat,
        /// Why the bytes have no decoding.
        source: ImportError,
    },
}

/// The refusal of `path` as a structure file, with what may be in it and what to name instead.
fn unknown_extension(path: &Path) -> String {
    let note = ImportFormat::unread_note(path).map_or_else(String::new, |note| format!("; {note}"));
    format!(
        "`{}` is not a structure file this build reads{note}; name a {} file",
        path.display(),
        ImportFormat::choices(),
    )
}

/// Opens the structure file at `path` and decodes it as the format its extension names.
///
/// # Errors
///
/// [`DecodeFileError`] for an extension naming no format, a file that cannot be opened, or
/// bytes [`decode_structure`] refuses.
///
/// # Panics
///
/// Those of [`decode_structure`].
pub fn decode_structure_file(path: &Path) -> Result<DecodedStructure, DecodeFileError> {
    let Some(format) = ImportFormat::from_path(path) else {
        return Err(DecodeFileError::UnknownExtension(path.to_owned()));
    };
    let reader = File::open(path)
        .map(BufReader::new)
        .map_err(|source| DecodeFileError::Io {
            path: path.to_owned(),
            source,
        })?;
    let file_name = path
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    decode_structure(reader, format, &file_name).map_err(|source| DecodeFileError::Decode {
        path: path.to_owned(),
        format,
        source,
    })
}

/// Decodes `reader`, a file `file_name` of `format`, into its stamped block grids.
///
/// # Errors
///
/// [`ImportError`] for bytes its reader refuses, no region, or a version past every target.
///
/// # Panics
///
/// When the built-in Bedrock pack lacks a targetable version's state map, which it is checked for.
pub fn decode_structure<R: Read>(
    reader: R,
    format: ImportFormat,
    file_name: &str,
) -> Result<DecodedStructure, ImportError> {
    let stem = stem(file_name);
    let mut losses = vec![SemanticLoss {
        unit: None,
        kind: LossKind::Intent,
        what: "an import recovers blocks and their regularity, not what the author meant: every \
               member it writes is a raw block or fill, and none names a wall, a window or a \
               material slot"
            .to_owned(),
    }];
    let (stamp, units) = match format {
        ImportFormat::Nbt => decode_nbt(reader, stem, &mut losses)?,
        ImportFormat::Litematic => decode_litematic(reader, &mut losses)?,
        ImportFormat::Schem => decode_schem(reader, stem, &mut losses)?,
        ImportFormat::Mcstructure => decode_mcstructure(reader, stem, &mut losses)?,
    };
    Ok(DecodedStructure {
        format,
        file_name: file_name.to_owned(),
        stamp,
        units,
        losses,
    })
}

/// The refusal of a file whose every body, `bodies`, holds no block other than `minecraft:air`.
fn air_only(bodies: &[String]) -> String {
    let named: Vec<String> = bodies.iter().map(|body| format!("`{body}`")).collect();
    let (subject, verb) = match named.as_slice() {
        [] => ("the file".to_owned(), "holds"),
        [one] => (one.clone(), "holds"),
        [rest @ .., last] => (format!("{} and {last}", rest.join(", ")), "hold"),
    };
    format!(
        "{subject} {verb} no block other than `minecraft:air`, and a scope that lowers to air \
         alone does not build (`E_PARTIAL_BUILD`), so there is nothing to write. Fix: save the \
         file again around the blocks it should hold"
    )
}

/// The loss of the body `name`, which holds no block other than `minecraft:air` and so is not
/// written.
fn air_only_loss(name: &str) -> SemanticLoss {
    SemanticLoss {
        unit: Some(name.to_owned()),
        kind: LossKind::AirOnly,
        what: "the body holds no block other than `minecraft:air`, and a scope that lowers to air \
               alone does not build (`E_PARTIAL_BUILD`), so it is not written"
            .to_owned(),
    }
}

/// `unit`, unless its grid holds no block other than `minecraft:air`, which `losses` then records,
/// as it records `air`, the chunks of `unit` left out.
fn written_unit(
    unit: GridUnit,
    air: &[AirChunk],
    losses: &mut Vec<SemanticLoss>,
) -> Option<GridUnit> {
    if unit.grid.holds_block() {
        lose_air_chunks(losses, &unit.name, air);
        return Some(unit);
    }
    losses.push(air_only_loss(&unit.name));
    None
}

/// Record in `losses` that `air`, the chunks of the unit `name` that hold no block other than
/// `minecraft:air`, are not written, when there are any.
fn lose_air_chunks(losses: &mut Vec<SemanticLoss>, name: &str, air: &[AirChunk]) {
    let named: Vec<String> = air
        .iter()
        .map(|chunk| format!("`{}`", chunk.name))
        .collect();
    let (subject, object) = match named.as_slice() {
        [] => return,
        [one] => (format!("its chunk {one} holds"), "it is"),
        [rest @ .., last] => (
            format!("its chunks {} and {last} hold", rest.join(", ")),
            "they are",
        ),
    };
    losses.push(SemanticLoss {
        unit: Some(name.to_owned()),
        kind: LossKind::AirOnly,
        what: format!(
            "{subject} no block other than `minecraft:air`, and a scope that lowers to air alone \
             does not build (`E_PARTIAL_BUILD`), so {object} not written; the `site` places each \
             other chunk where it stands"
        ),
    });
}

/// `grid` with each entry given the default state `view` gives its block, where it gives one.
fn defaulted(grid: &BlockGrid, view: &PackView<'_>) -> BlockGrid {
    let palette = grid
        .palette()
        .iter()
        .map(|entry| GridEntry {
            defaults: view
                .default_state(&entry.state.id)
                .cloned()
                .unwrap_or_default(),
            ..entry.clone()
        })
        .collect();
    BlockGrid::new(grid.dims(), palette, grid.voxels().to_vec())
        .expect("the grid's voxels fill its extents and index its palette")
}

/// `file_name` without its extension.
fn stem(file_name: &str) -> &str {
    Path::new(file_name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(file_name)
}

/// The stamp and grid of a Java structure file.
fn decode_nbt<R: Read>(
    reader: R,
    stem: &str,
    losses: &mut Vec<SemanticLoss>,
) -> Result<(ImportStamp, Vec<GridUnit>), ImportError> {
    let read = read_structure(reader)?;
    let stamp = java_stamp(read.data_version)?;
    let unit = GridUnit {
        name: unit_names([(stem, read.volume.dims())]).remove(0),
        grid: grid::java_grid(&read.volume),
        corner: (0, 0, 0),
        comment: Vec::new(),
    };
    let air = unit.air_chunks();
    let name = &unit.name;
    lose_block_entities(losses, name, read.volume.block_entities());
    lose_entities(losses, name, &read.entities);
    let voids = cells_outside(&read.voids, unit.grid.dims(), &air);
    if voids > 0 && unit.grid.holds_block() {
        losses.push(void_loss(name, voids));
    }
    if read.palettes > 1 {
        losses.push(SemanticLoss {
            unit: Some(name.clone()),
            kind: LossKind::ExtraPalettes,
            what: format!(
                "the file holds {} palettes, of which a placement picks one at random; the \
                 import reads only the first",
                read.palettes
            ),
        });
    }
    Ok((
        stamp,
        written_unit(unit, &air, losses).into_iter().collect(),
    ))
}

/// The stamp and grids of a `.litematic`, a grid per region.
fn decode_litematic<R: Read>(
    reader: R,
    losses: &mut Vec<SemanticLoss>,
) -> Result<(ImportStamp, Vec<GridUnit>), ImportError> {
    let read = read_litematic(reader)?;
    if read.regions.is_empty() {
        return Err(ImportError::NoRegions);
    }
    let stamp = java_stamp(read.data_version)?;
    let names = unit_names(
        read.regions
            .iter()
            .map(|region| (region.name.as_str(), region.volume.dims())),
    );
    let units = read
        .regions
        .iter()
        .zip(names)
        .filter_map(|(region, name)| {
            lose_block_entities(losses, &name, region.volume.block_entities());
            lose_entities(losses, &name, &region.entities);
            let (x, y, z) = region.min_corner;
            let unit = GridUnit {
                name,
                grid: grid::java_grid(&region.volume),
                corner: region.min_corner,
                comment: vec![format!(
                    "region `{}`, its minimum corner at {x},{y},{z} of the schematic",
                    region.name
                )],
            };
            let air = unit.air_chunks();
            written_unit(unit, &air, losses)
        })
        .collect();
    Ok((stamp, units))
}

/// The stamp and grid of a `.schem`.
fn decode_schem<R: Read>(
    reader: R,
    stem: &str,
    losses: &mut Vec<SemanticLoss>,
) -> Result<(ImportStamp, Vec<GridUnit>), ImportError> {
    let read = read_schem(reader)?;
    let stamp = java_stamp(read.data_version)?;
    let name = unit_names([(stem, read.volume.dims())]).remove(0);
    lose_block_entities(losses, &name, read.volume.block_entities());
    lose_entities(losses, &name, &read.entities);
    let (x, y, z) = read.offset;
    // Version 2 leaves what `Offset` means open, so only version 3's is worded as a paste.
    let comment = if read.offset == (0, 0, 0) {
        Vec::new()
    } else if read.version >= 3 {
        vec![format!("pasted at an offset of {x},{y},{z}")]
    } else {
        vec![format!("stored with an `Offset` of {x},{y},{z}")]
    };
    let unit = GridUnit {
        name,
        grid: grid::java_grid(&read.volume),
        corner: (0, 0, 0),
        comment,
    };
    let air = unit.air_chunks();
    Ok((
        stamp,
        written_unit(unit, &air, losses).into_iter().collect(),
    ))
}

/// The stamp and grid of a `.mcstructure`.
fn decode_mcstructure<R: Read>(
    reader: R,
    stem: &str,
    losses: &mut Vec<SemanticLoss>,
) -> Result<(ImportStamp, Vec<GridUnit>), ImportError> {
    let read = read_mcstructure(reader)?;
    let (stamp, grid::BedrockGrid { grid, lost }) = bedrock_stamp(&read.volume)?;
    let (x, y, z) = read.world_origin;
    let unit = GridUnit {
        name: unit_names([(stem, read.volume.dims())]).remove(0),
        grid,
        corner: (0, 0, 0),
        comment: if read.world_origin == (0, 0, 0) {
            Vec::new()
        } else {
            vec![format!("saved from {x},{y},{z} of its world")]
        },
    };
    let air = unit.air_chunks();
    let name = &unit.name;
    lose_block_entities(losses, name, read.volume.block_entities());
    lose_entities(losses, name, &read.entities);
    bedrock_losses(losses, &unit, &stamp, &lost, &air);
    for (key, cells) in &read.other_position_data {
        losses.push(SemanticLoss {
            unit: Some(name.clone()),
            kind: LossKind::PositionData,
            what: format!(
                "`block_position_data` holds `{key}` at {}, which no raw member carries; it is \
                 not written",
                cells_word(*cells)
            ),
        });
    }
    let held = unit.grid.holds_block();
    if held {
        lose_air_chunks(losses, &unit.name, &air);
    }
    Ok((stamp, held.then_some(unit).into_iter().collect()))
}

/// Decodes `reader`, a file `file_name` of `format`, and writes it as raw members.
///
/// # Errors
///
/// Those of [`decode_structure`], [`ImportError::AirOnly`] for a file of air alone, and
/// [`ImportError::Transliterate`] when the grids have no transliteration at the stamped target.
///
/// # Panics
///
/// Those of [`decode_structure`].
pub fn import_raw<R: Read>(
    reader: R,
    format: ImportFormat,
    file_name: &str,
) -> Result<RawImport, ImportError> {
    let decoded = decode_structure(reader, format, file_name)?;
    if decoded.units.is_empty() {
        let bodies = decoded
            .losses
            .iter()
            .filter(|loss| loss.kind == LossKind::AirOnly)
            .filter_map(|loss| loss.unit.clone())
            .collect();
        return Err(ImportError::AirOnly { bodies });
    }
    let stamp = Stamp {
        edition: decoded.stamp.edition(),
        mc_version: decoded.stamp.mc_version().to_owned(),
        comment: decoded.header(),
    };
    let transliteration = transliterate(&decoded.units, &stamp, &decoded.registry())?;
    Ok(RawImport {
        decoded,
        transliteration,
    })
}

/// The Java target a file saved at `data_version` is stamped with.
fn java_stamp(data_version: i32) -> Result<ImportStamp, ImportError> {
    let (versions, fit) =
        stamp::candidates(Edition::Java, data_version, |row| Some(row.data_version))
            .map_err(ImportError::Unshipped)?;
    let version = versions
        .into_iter()
        .next()
        .expect("a candidate list is never empty");
    let saved = SavedVersion {
        version: data_version,
        fit,
    };
    Ok(ImportStamp::new(Edition::Java, version, Some(saved)))
}

/// The Bedrock target `volume` is stamped with, and its grid there: of the shipped targets its
/// newest block version names, the oldest whose state map spells every block, else the oldest that
/// spells the most.
fn bedrock_stamp(volume: &BedrockVolume) -> Result<(ImportStamp, grid::BedrockGrid), ImportError> {
    let pack = builtin_pack(Edition::Bedrock);
    let saved = volume
        .palette()
        .iter()
        .filter_map(|entry| entry.version)
        .max();
    let (versions, saved) = match saved {
        Some(version) => {
            let (versions, fit) =
                stamp::candidates(Edition::Bedrock, version, |row| row.block_version)
                    .map_err(ImportError::Unshipped)?;
            (versions, Some(SavedVersion { version, fit }))
        }
        None => (vec![pack.data_versions().latest.clone()], None),
    };
    let mut fewest_unspelled: Option<(ImportStamp, grid::BedrockGrid)> = None;
    for version in versions {
        let states = pack
            .states_at(&version)
            .expect("the loader refuses a pack without a state map for a targetable version");
        let view = pack.view(Some(&version));
        let grid = grid::bedrock_grid(volume, &states, &view)
            .map_err(|grid::GridPaletteTooLarge| ImportError::GridPaletteTooLarge)?;
        let stamp = ImportStamp::new(Edition::Bedrock, version.clone(), saved);
        if grid.lost.unspelled.is_empty() {
            return Ok((stamp, grid));
        }
        if fewest_unspelled
            .as_ref()
            .is_none_or(|(_, kept)| grid.lost.unspelled.len() < kept.lost.unspelled.len())
        {
            fewest_unspelled = Some((stamp, grid));
        }
    }
    Ok(fewest_unspelled.expect("a candidate list is never empty"))
}

/// Record in `losses` what `unit`'s grid does not hold of its Bedrock volume outside `air`, the
/// chunks left out, and the body's own loss when it holds no block other than `minecraft:air`.
fn bedrock_losses(
    losses: &mut Vec<SemanticLoss>,
    unit: &GridUnit,
    stamp: &ImportStamp,
    volume_losses: &grid::BedrockLosses,
    air: &[AirChunk],
) {
    let name = unit.name.as_str();
    let held = unit.grid.holds_block();
    let voids = cells_outside(&volume_losses.voids, unit.grid.dims(), air);
    if voids > 0 && held {
        losses.push(void_loss(name, voids));
    }
    if !held {
        losses.push(air_only_loss(name));
    }
    let mut lose = |kind: LossKind, what: String| {
        losses.push(SemanticLoss {
            unit: Some(name.to_owned()),
            kind,
            what,
        });
    };
    for unspelled in &volume_losses.unspelled {
        lose(
            LossKind::Unspelled,
            unspelled_loss(unspelled, stamp.mc_version()),
        );
    }
    if volume_losses.dried > 0 {
        lose(
            LossKind::Dried,
            format!(
                "water stands at {} whose block cannot hold it as `waterlogged`; the water is not \
             written",
                cells_word(volume_losses.dried)
            ),
        );
    }
    let void_water = cells_outside(&volume_losses.void_water, unit.grid.dims(), air);
    if void_water > 0 && held {
        lose(
            LossKind::VoidWater,
            format!(
                "water stands over a structure void at {}, which the import writes as air; the \
                 water is not written",
                cells_word(void_water)
            ),
        );
    }
    if volume_losses.flooded > 0 {
        lose(
            LossKind::Flooded,
            format!(
                "the written block stands in water at {} where the file's second layer holds none, \
             since that block always does",
                cells_word(volume_losses.flooded)
            ),
        );
    }
    for (block, cells) in &volume_losses.layered {
        lose(
            LossKind::Layered,
            format!(
                "the second layer holds `{block}` at {}, which no raw member writes; it is not \
                 written",
                cells_word(*cells)
            ),
        );
    }
}

/// What the loss of `unspelled`, which no canonical state at bedrock `version` writes, says: why,
/// and that it is written by its id alone.
fn unspelled_loss(unspelled: &grid::Unspelled, version: &str) -> String {
    let grid::Unspelled {
        block,
        why,
        cells,
        derives_connections,
    } = unspelled;
    let block = format!("`{block}` ({})", cells_word(*cells));
    let builds = if *derives_connections {
        "so it is written by its id alone and builds that block's default states, its connection \
         states as the rules derive them"
    } else {
        "so it is written by its id alone and builds that block's default states"
    };
    let unbuilt =
        format!("{block} is written by its id alone, which bedrock {version} does not build");
    match why {
        grid::Unwritten::Untyped { keys } => {
            let quoted: Vec<String> = keys.iter().map(|key| format!("`{key}`")).collect();
            let quoted: Vec<&str> = quoted.iter().map(String::as_str).collect();
            let tags = if keys.len() == 1 { "a tag" } else { "tags" };
            format!(
                "{block} stores {} as {tags} other than a byte, an int or a string, which no state \
                 map reads, {builds}",
                and_list(&quoted)
            )
        }
        grid::Unwritten::NoSpelling(NoCanonicalSpelling::NoState) => {
            format!("{block} has no canonical state at bedrock {version}, {builds}")
        }
        grid::Unwritten::NoSpelling(NoCanonicalSpelling::Unsearched { java }) => format!(
            "{block} is not searched for a canonical state at bedrock {version}, since the values \
             `{java}` reads its states from there take more than {MOST_COMBINATIONS} \
             combinations, {builds}"
        ),
        grid::Unwritten::NoSpelling(NoCanonicalSpelling::Undeclared { ids }) => {
            let spelled = match ids.as_slice() {
                [id] => format!("`{id}`, which bedrock {version} does not declare"),
                ids => format!(
                    "`{}`, neither of which bedrock {version} declares",
                    ids.join("` or `")
                ),
            };
            format!("{unbuilt}: it is spelled {spelled}")
        }
        grid::Unwritten::NoSpelling(NoCanonicalSpelling::JavaUndeclared {
            java,
            line,
            written,
        }) => {
            let line = spelled_line(line);
            let respelled = match written.as_ref() {
                Ok(form) => format!("writes `{line}` as `{}`", spelled_form(form)),
                Err(refusal) => format!("refuses `{line}`: {}", refusal_reason(refusal)),
            };
            format!(
                "{block} is a state of `{java}`, which bedrock {version} does not declare, and the \
                 state map {respelled}; {builds}"
            )
        }
        grid::Unwritten::NoSpelling(NoCanonicalSpelling::Refused(refusal)) => {
            format!("{unbuilt}: {}", refusal_reason(refusal))
        }
    }
}

/// `line` as a source writes it, `id[key=value,...]`.
fn spelled_line(line: &BlockState) -> String {
    if line.properties.is_empty() {
        line.id.clone()
    } else {
        format!("{}[{}]", line.id, line.properties_text())
    }
}

/// `form` as a `block_palette` entry spells it, a byte state as 0 or 1.
fn spelled_form(form: &BedrockForm) -> String {
    if form.states.is_empty() {
        return form.id.clone();
    }
    let pairs: Vec<String> = form
        .states
        .iter()
        .map(|(key, value)| match value {
            StateValue::Bool(bit) => format!("{key}={}", u8::from(*bit)),
            other => format!("{key}={other}"),
        })
        .collect();
    format!("{}[{}]", form.id, pairs.join(","))
}

/// Why the state map refuses a line, as a clause.
fn refusal_reason(refusal: &StateRefusal) -> String {
    match refusal {
        StateRefusal::Unmapped { reason } => reason.clone(),
        StateRefusal::UnknownProperty { key, .. } => {
            format!("its Java block has no `{key}` there")
        }
        StateRefusal::UnknownValue { key, value, .. } => {
            format!("its Java block takes no `{key}={value}` there")
        }
    }
}

/// `1 cell` or `n cells`.
fn cells_word(cells: usize) -> String {
    if cells == 1 {
        "1 cell".to_owned()
    } else {
        format!("{cells} cells")
    }
}

/// How many of the cells `marked` sets, in [`Dims::index`] order over `dims`, lie in no chunk of
/// `left_out`.
fn cells_outside(marked: &[bool], dims: Dims, left_out: &[AirChunk]) -> usize {
    marked
        .iter()
        .enumerate()
        .filter(|&(cell, &set)| {
            set && dims
                .position(cell)
                .is_some_and(|cell| !left_out.iter().any(|chunk| chunk.contains(cell)))
        })
        .count()
}

/// The loss of `cells` structure voids, written as air.
fn void_loss(name: &str, cells: usize) -> SemanticLoss {
    let verb = if cells == 1 { "holds" } else { "hold" };
    SemanticLoss {
        unit: Some(name.to_owned()),
        kind: LossKind::StructureVoids,
        what: format!(
            "{} {verb} a structure void, which a placement leaves as the world has it, and the \
             import writes air there, which a placement clears",
            cells_word(cells)
        ),
    }
}

/// The loss of `block_entities`, which an import does not write.
fn lose_block_entities(
    losses: &mut Vec<SemanticLoss>,
    name: &str,
    block_entities: &[StoredBlockEntity],
) {
    if block_entities.is_empty() {
        return;
    }
    losses.push(SemanticLoss {
        unit: Some(name.to_owned()),
        kind: LossKind::BlockEntities,
        what: format!(
            "{} not written, since an import writes no block entity data, such as a chest's \
             contents or a command block's command: {}",
            counted(
                block_entities.len(),
                "block entity is",
                "block entities are"
            ),
            listed(&grid::block_entity_ids(block_entities))
        ),
    });
}

/// The loss of `entities`, which an import does not write.
fn lose_entities(
    losses: &mut Vec<SemanticLoss>,
    name: &str,
    entities: &[cairn_lang_nbt::tag::Compound],
) {
    if entities.is_empty() {
        return;
    }
    losses.push(SemanticLoss {
        unit: Some(name.to_owned()),
        kind: LossKind::Entities,
        what: format!(
            "{} not written, since an import writes blocks only: {}",
            counted(entities.len(), "entity is", "entities are"),
            listed(&grid::entity_ids(entities))
        ),
    });
}

/// `1 <one>` or `n <many>`.
fn counted(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// Each id after its count, comma-joined.
fn listed(ids: &[(String, usize)]) -> String {
    ids.iter()
        .map(|(id, n)| format!("{n} `{id}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests;
