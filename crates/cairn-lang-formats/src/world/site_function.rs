//! The data pack function that places a site in a Java world.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::site_layout::{SiteLayout, relative_coordinates};

use super::level_dat::WorldVersion;
use super::structure_id::StructureId;

/// The first `DataVersion`, 24w21a's, whose data packs keep functions in `function/`; an older
/// world reads them from `functions/`.
const FUNCTION_FOLDER_FROM: i32 = 3946;

/// The data pack format of 24w21a.
const FUNCTION_FOLDER_FORMAT: i32 = 45;

/// The data pack format of 1.20.4, the oldest release a structure file is built for.
const OLDEST_FORMAT: i32 = 26;

/// The name of the data pack every site's function is installed in.
pub const DATA_PACK: &str = "cairn";

/// A command that places a structure at an offset from where it is run, without its `/`.
#[must_use]
pub fn place_template(id: &StructureId, offset: [i32; 3]) -> String {
    format!("place template {id} {}", relative_coordinates(offset))
}

/// The function that places each part of `layout` under the id at its index in `ids`.
#[must_use]
pub fn site_function(layout: &SiteLayout, ids: &[StructureId]) -> String {
    let mut text = format!(
        "# Places the site `{}` from where the function is run.\n",
        layout.site
    );
    for (part, id) in layout.parts.iter().zip(ids) {
        writeln!(text, "{}", place_template(id, part.offset)).expect("a String takes any text");
    }
    text
}

/// The file under the Java world folder `world`, saved at `version`, that holds the function `id`
/// of [`DATA_PACK`].
#[must_use]
pub fn function_file(world: &Path, version: &WorldVersion, id: &StructureId) -> PathBuf {
    let mut path = pack_folder(world)
        .join("data")
        .join(id.namespace().as_str())
        .join(if in_function_folder(version) {
            "function"
        } else {
            "functions"
        });
    path.extend(id.name().split('/'));
    path.as_mut_os_string().push(".mcfunction");
    path
}

/// The `pack.mcmeta` of [`DATA_PACK`] under the Java world folder `world`, and its contents for a
/// world saved at `version`.
#[must_use]
pub fn data_pack_meta(world: &Path, version: &WorldVersion) -> (PathBuf, String) {
    // Each range is the releases that read a function from the folder this version does.
    let (min, max) = if in_function_folder(version) {
        (FUNCTION_FOLDER_FORMAT, i32::MAX)
    } else {
        (OLDEST_FORMAT, FUNCTION_FOLDER_FORMAT - 1)
    };
    let meta = serde_json::json!({
        "pack": {
            "description": "Functions that place the sites Cairn built",
            "pack_format": min,
            "supported_formats": [min, max],
            "min_format": min,
            "max_format": max,
        }
    });
    (
        pack_folder(world).join("pack.mcmeta"),
        format!("{meta:#}\n"),
    )
}

fn pack_folder(world: &Path) -> PathBuf {
    world.join("datapacks").join(DATA_PACK)
}

fn in_function_folder(version: &WorldVersion) -> bool {
    version.data_version >= FUNCTION_FOLDER_FROM
}
