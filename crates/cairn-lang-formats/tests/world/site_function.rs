//! The data pack function that places a site, and the folders a world's version reads it from.

use std::path::Path;

use cairn_lang_core::SiteName;
use cairn_lang_formats::site_layout::{SiteLayout, SitePart};
use cairn_lang_formats::world::{
    DEFAULT_NAMESPACE, Namespace, StructureId, WorldVersion, data_pack_meta, function_file,
    site_function,
};
use serde_json::{Value, json};

fn id(name: &str) -> StructureId {
    StructureId::new(&Namespace::new(DEFAULT_NAMESPACE).expect("valid"), name).expect("valid")
}

/// A world the game last saved at `data_version`.
fn saved_at(data_version: i32) -> WorldVersion {
    WorldVersion {
        data_version,
        name: None,
    }
}

fn part(name: &str, offset: [i32; 3]) -> SitePart {
    SitePart {
        name: name.to_owned(),
        offset,
        size: [9, 6, 7],
    }
}

#[test]
fn a_site_function_places_each_part_under_its_id_in_order() {
    let layout = SiteLayout {
        site: SiteName::new("hamlet").expect("valid"),
        parts: vec![part("home1", [0, 0, 0]), part("home2", [15, -1, -14])],
    };
    assert_eq!(
        site_function(&layout, &[id("home1"), id("north/home2")]),
        "# Places the site `hamlet` from where the function is run.\n\
         place template minecraft:home1 ~ ~ ~\n\
         place template minecraft:north/home2 ~15 ~-1 ~-14\n"
    );
}

#[test]
fn a_function_lies_in_the_folder_its_worlds_version_reads() {
    let world = Path::new("saves/New World");
    for (data_version, folder) in [(3945, "functions"), (3946, "function")] {
        assert_eq!(
            function_file(world, &saved_at(data_version), &id("towns/hamlet")),
            world.join(format!(
                "datapacks/cairn/data/minecraft/{folder}/towns/hamlet.mcfunction"
            )),
            "{data_version}"
        );
    }
}

#[test]
fn the_data_pack_declares_the_releases_that_read_its_function_folder() {
    let world = Path::new("saves/New World");
    for (data_version, min, max) in [(3945, 26, 44), (3946, 45, i32::MAX)] {
        let (path, meta) = data_pack_meta(world, &saved_at(data_version));
        assert_eq!(path, world.join("datapacks/cairn/pack.mcmeta"));
        assert_eq!(
            serde_json::from_str::<Value>(&meta).expect("JSON"),
            json!({
                "pack": {
                    "description": "Functions that place the sites Cairn built",
                    "pack_format": min,
                    "supported_formats": [min, max],
                    "min_format": min,
                    "max_format": max,
                }
            }),
            "{data_version}"
        );
    }
}
