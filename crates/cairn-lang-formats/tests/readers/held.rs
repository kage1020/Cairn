//! What a reader holds whole of one file: NBT past [`MAX_HELD_NBT`], counted over the whole file,
//! is refused by the field that passes it, and a palette past a block array's is refused before an
//! entry of it is read.

use cairn_lang_core::block_array::PALETTE_CAPACITY;
use cairn_lang_formats::MAX_HELD_NBT;
use cairn_lang_formats::bedrock_structure::{McStructureReadError, read_mcstructure};
use cairn_lang_formats::java_structure::{StructureReadError, read_structure};
use cairn_lang_formats::litematic::{LitematicReadError, read_litematic};
use cairn_lang_formats::schem::{SchemReadError, read_schem};
use cairn_lang_nbt::tag::{List, Tag};
use cairn_lang_nbt::{
    CompoundStream, NbtIoError, stream_bedrock_uncompressed, stream_java_uncompressed,
};

use crate::common::gzip;
use crate::mcstructure::one_stone;

/// What writes the entries of a compound.
type Body<'a> = &'a dyn Fn(&mut CompoundStream<'_, Vec<u8>>) -> Result<(), NbtIoError>;

/// Writes `junk`, a list of `len` one-byte tags.
fn junk_of(compound: &mut CompoundStream<'_, Vec<u8>>, len: usize) -> Result<(), NbtIoError> {
    compound.list("junk", 1, len, |list| {
        (0..len).try_for_each(|_| list.item(&Tag::Byte(0)))
    })
}

/// Writes `junk`, whose tags' slots alone take more than [`MAX_HELD_NBT`].
fn junk(compound: &mut CompoundStream<'_, Vec<u8>>) -> Result<(), NbtIoError> {
    junk_of(compound, MAX_HELD_NBT / size_of::<Tag>() + 1)
}

/// Writes `junk`, whose tags' slots alone take just over half of [`MAX_HELD_NBT`].
fn half(compound: &mut CompoundStream<'_, Vec<u8>>) -> Result<(), NbtIoError> {
    junk_of(compound, MAX_HELD_NBT / 2 / size_of::<Tag>() + 1)
}

/// The gzip-wrapped Java root `body` writes.
fn java(body: impl FnOnce(&mut CompoundStream<'_, Vec<u8>>) -> Result<(), NbtIoError>) -> Vec<u8> {
    let mut bytes = Vec::new();
    stream_java_uncompressed(&mut bytes, "", body).expect("the root writes");
    gzip(&bytes)
}

/// The Bedrock root `body` writes.
fn bedrock(
    body: impl FnOnce(&mut CompoundStream<'_, Vec<u8>>) -> Result<(), NbtIoError>,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    stream_bedrock_uncompressed(&mut bytes, "", body).expect("the root writes");
    bytes
}

/// The refusal of the field `path`.
fn held_too_much(path: &str) -> String {
    format!(
        "reading `{path}` takes the NBT this reader holds of one file past {MAX_HELD_NBT} bytes; \
         the file's entities, block entity data, palettes and metadata must fit together"
    )
}

/// A gzip-wrapped Java structure of `len` blocks in a row along `z`, its palette `palette_len`
/// chests, each `blocks` entry holding beside its `state` and `pos` what `entry` writes for it.
fn chests(len: usize, palette_len: usize, entry: impl Fn(usize) -> Body<'static>) -> Vec<u8> {
    java(|root| {
        root.tag("DataVersion", &Tag::Int(4189))?;
        let row = i32::try_from(len).expect("a short row");
        root.tag("size", &Tag::List(List::of_ints([1, 1, row])))?;
        root.list("palette", 10, palette_len, |list| {
            (0..palette_len).try_for_each(|_| {
                list.compound(|state| state.tag("Name", &Tag::String("minecraft:chest".to_owned())))
            })
        })?;
        root.list("blocks", 10, len, |list| {
            (0..len).try_for_each(|z| {
                list.compound(|block| {
                    block.tag("state", &Tag::Int(0))?;
                    let z = i32::try_from(z).expect("a short row");
                    block.tag("pos", &Tag::List(List::of_ints([0, 0, z])))?;
                    entry(usize::try_from(z).expect("a cell"))(block)
                })
            })
        })?;
        root.list("entities", 10, 0, |_| Ok(()))
    })
}

/// Writes a chest's `nbt`, holding what `body` writes beside its `id`.
fn chest(block: &mut CompoundStream<'_, Vec<u8>>, body: Body<'_>) -> Result<(), NbtIoError> {
    block.compound("nbt", |nbt| {
        nbt.tag("id", &Tag::String("minecraft:chest".to_owned()))?;
        body(nbt)
    })
}

#[test]
fn a_structure_file_holding_more_nbt_than_a_reader_holds_is_refused_by_the_field() {
    let entities = java(|root| root.list("entities", 10, 1, |list| list.compound(junk)));
    let block_entity = java(|root| {
        root.list("blocks", 10, 1, |list| {
            list.compound(|block| block.compound("nbt", junk))
        })
    });
    for (bytes, path) in [(entities, "entities"), (block_entity, "blocks[0].nbt")] {
        let err = read_structure(bytes.as_slice()).expect_err("the file is refused");
        assert!(
            matches!(&err, StructureReadError::HeldTooMuch { path: at, limit: MAX_HELD_NBT } if at == path),
            "{err:?}"
        );
        assert_eq!(err.to_string(), held_too_much(path));
    }
}

#[test]
fn a_mcstructure_holding_more_nbt_than_a_reader_holds_is_refused_by_the_field() {
    let entities = bedrock(|root| {
        root.compound("structure", |structure| {
            structure.list("entities", 10, 1, |list| list.compound(junk))
        })
    });
    let block_entity = bedrock(|root| {
        root.compound("structure", |structure| {
            structure.compound("palette", |palettes| {
                palettes.compound("default", |default| {
                    default.compound("block_position_data", |data| {
                        data.compound("0", |entry| entry.compound("block_entity_data", junk))
                    })
                })
            })
        })
    });
    for (bytes, path) in [
        (entities, "structure.entities"),
        (
            block_entity,
            "structure.palette.default.block_position_data.0",
        ),
    ] {
        let err = read_mcstructure(bytes.as_slice()).expect_err("the file is refused");
        assert!(
            matches!(&err, McStructureReadError::HeldTooMuch { path: at, limit: MAX_HELD_NBT } if at == path),
            "{err:?}"
        );
        assert_eq!(err.to_string(), held_too_much(path));
    }
}

#[test]
fn a_litematic_holding_more_nbt_than_a_reader_holds_is_refused_by_the_field() {
    let region = |list_name: &'static str| {
        java(move |root| {
            root.compound("Regions", |regions| {
                regions.compound("house", |region| {
                    region.list(list_name, 10, 1, |list| list.compound(junk))
                })
            })
        })
    };
    for (bytes, path) in [
        (region("Entities"), "Regions.house.Entities[0]"),
        (region("TileEntities"), "Regions.house.TileEntities[0]"),
    ] {
        let err = read_litematic(bytes.as_slice()).expect_err("the file is refused");
        assert!(
            matches!(&err, LitematicReadError::HeldTooMuch { path: at, limit: MAX_HELD_NBT } if at == path),
            "{err:?}"
        );
        assert_eq!(err.to_string(), held_too_much(path));
    }
}

/// The names `Regions` stores are kept to refuse one stored twice, whatever each entry holds.
#[test]
fn a_litematic_whose_region_names_take_more_than_a_reader_holds_is_refused_at_regions() {
    let names = MAX_HELD_NBT / (2 * (size_of::<String>() + 1)) + 1;
    let bytes = java(|root| {
        root.compound("Regions", |regions| {
            (0..names).try_for_each(|name| regions.tag(&name.to_string(), &Tag::Byte(0)))
        })
    });
    let err = read_litematic(bytes.as_slice()).expect_err("the file is refused");
    assert!(
        matches!(&err, LitematicReadError::HeldTooMuch { path, limit: MAX_HELD_NBT } if path == "Regions"),
        "{err:?}"
    );
    assert_eq!(err.to_string(), held_too_much("Regions"));
}

#[test]
fn a_schem_holding_more_nbt_than_a_reader_holds_is_refused_by_the_field() {
    let entities = java(|root| {
        root.compound("Schematic", |schematic| {
            schematic.list("Entities", 10, 1, |list| list.compound(junk))
        })
    });
    let block_entity = java(|root| {
        root.compound("Schematic", |schematic| {
            schematic.compound("Blocks", |blocks| {
                blocks.list("BlockEntities", 10, 1, |list| list.compound(junk))
            })
        })
    });
    let metadata = java(|root| {
        root.compound("Schematic", |schematic| {
            schematic.compound("Metadata", junk)
        })
    });
    for (bytes, path) in [
        (entities, "Schematic.Entities[0]"),
        (block_entity, "Schematic.Blocks.BlockEntities[0]"),
        (metadata, "Schematic.Metadata"),
    ] {
        let err = read_schem(bytes.as_slice()).expect_err("the file is refused");
        assert!(
            matches!(&err, SchemReadError::HeldTooMuch { path: at, limit: MAX_HELD_NBT } if at == path),
            "{err:?}"
        );
        assert_eq!(err.to_string(), held_too_much(path));
    }
}

/// The bytes that open a list of compounds declaring `len` items, its name `name` if it has one,
/// with nothing after them.
fn compounds_declared(name: Option<&str>, len: i32, big_endian: bool) -> Vec<u8> {
    let mut bytes = Vec::new();
    if let Some(name) = name {
        bytes.push(9);
        let len = u16::try_from(name.len()).expect("a short name");
        bytes.extend(if big_endian {
            len.to_be_bytes()
        } else {
            len.to_le_bytes()
        });
        bytes.extend(name.as_bytes());
    }
    bytes.push(10);
    bytes.extend(if big_endian {
        len.to_be_bytes()
    } else {
        len.to_le_bytes()
    });
    bytes
}

#[test]
fn a_palette_past_a_block_array_is_refused_before_an_entry_of_it_is_read() {
    let declared = i32::try_from(PALETTE_CAPACITY + 1).expect("a list length");
    let refused = |err: &StructureReadError| {
        matches!(
            err,
            StructureReadError::PaletteTooLarge { len, limit: PALETTE_CAPACITY } if *len == PALETTE_CAPACITY + 1
        )
    };
    let mut palette = vec![10, 0, 0];
    palette.extend(compounds_declared(Some("palette"), declared, true));
    let err = read_structure(gzip(&palette).as_slice()).expect_err("the file is refused");
    assert!(refused(&err), "{err:?}");

    let mut palettes = vec![10, 0, 0, 9, 0, 8];
    palettes.extend(b"palettes");
    palettes.extend([9, 0, 0, 0, 1]);
    palettes.extend(compounds_declared(None, declared, true));
    let err = read_structure(gzip(&palettes).as_slice()).expect_err("the file is refused");
    assert!(refused(&err), "{err:?}");

    let mut mcstructure = vec![10, 0, 0];
    for name in ["structure", "palette", "default"] {
        mcstructure.push(10);
        mcstructure.extend(u16::try_from(name.len()).expect("short").to_le_bytes());
        mcstructure.extend(name.as_bytes());
    }
    mcstructure.extend(compounds_declared(Some("block_palette"), declared, false));
    let err = read_mcstructure(mcstructure.as_slice()).expect_err("the file is refused");
    assert!(
        matches!(
            err,
            McStructureReadError::PaletteTooLarge { len, limit: PALETTE_CAPACITY } if len == PALETTE_CAPACITY + 1
        ),
        "{err:?}"
    );
}

#[test]
fn a_palette_of_as_many_entries_as_a_block_array_holds_reads() {
    let read = read_structure(chests(1, PALETTE_CAPACITY, |_| &|_| Ok(())).as_slice())
        .expect("the structure file reads");
    assert_eq!(read.volume.palette().len(), PALETTE_CAPACITY);

    let mut root = one_stone();
    let palette = block_palette_mut(&mut root);
    let entry = palette.items[0].clone();
    palette.items = vec![entry; PALETTE_CAPACITY];
    let mut bytes = Vec::new();
    cairn_lang_formats::bedrock_structure::write_mcstructure(&mut bytes, &root)
        .expect("the root writes");
    let read = read_mcstructure(bytes.as_slice()).expect("the `.mcstructure` reads");
    assert_eq!(read.volume.palette().len(), PALETTE_CAPACITY);
}

/// The `block_palette` of `root`'s `default` palette.
fn block_palette_mut(root: &mut cairn_lang_nbt::tag::Compound) -> &mut List {
    let mut tag = root.entries.get_mut("structure");
    for name in ["palette", "default", "block_palette"] {
        let Some(Tag::Compound(compound)) = tag else {
            panic!("`{name}` is under a compound");
        };
        tag = compound.entries.get_mut(name);
    }
    let Some(Tag::List(list)) = tag else {
        panic!("`block_palette` is a list");
    };
    list
}

#[test]
fn a_structure_file_is_refused_at_the_block_entity_that_takes_what_it_holds_past_the_limit() {
    let both = chests(2, 1, |_| &|block| chest(block, &half));
    let err = read_structure(both.as_slice()).expect_err("the file is refused");
    assert_eq!(err.to_string(), held_too_much("blocks[1].nbt"));

    let first = chests(2, 1, |z| {
        if z == 0 {
            &|block| chest(block, &half)
        } else {
            &|block| chest(block, &|_| Ok(()))
        }
    });
    let read = read_structure(first.as_slice()).expect("one half reads");
    let kept: Vec<_> = read
        .volume
        .block_entities()
        .iter()
        .map(|entity| (entity.pos, entity.id.as_str(), entity.data.entries.len()))
        .collect();
    assert_eq!(
        kept,
        [
            ((0, 0, 0), "minecraft:chest", 1),
            ((0, 0, 1), "minecraft:chest", 0)
        ]
    );
}

#[test]
fn a_structure_file_holds_nothing_of_a_blocks_entry_but_its_nbt() {
    let read = read_structure(chests(3, 1, |_| &half).as_slice())
        .expect("entries without `nbt` keep nothing");
    assert_eq!(read.volume.block_entities(), []);
}

#[test]
fn a_mcstructure_is_refused_at_the_field_that_takes_what_it_holds_past_the_limit() {
    let bytes = bedrock(|root| {
        root.compound("structure", |structure| {
            structure.list("entities", 10, 1, |list| list.compound(half))?;
            structure.compound("palette", |palettes| {
                palettes.compound("default", |default| {
                    default.compound("block_position_data", |data| {
                        data.compound("0", |entry| entry.compound("block_entity_data", half))
                    })
                })
            })
        })
    });
    let err = read_mcstructure(bytes.as_slice()).expect_err("the file is refused");
    assert_eq!(
        err.to_string(),
        held_too_much("structure.palette.default.block_position_data.0")
    );
}

#[test]
fn a_mcstructure_is_refused_at_block_position_data_whose_entries_take_it_past_the_limit() {
    let entries = MAX_HELD_NBT / size_of::<(String, Tag)>() + 1;
    let bytes = bedrock(|root| {
        root.compound("structure", |structure| {
            structure.compound("palette", |palettes| {
                palettes.compound("default", |default| {
                    default.compound("block_position_data", |data| {
                        (0..entries).try_for_each(|key| data.tag(&key.to_string(), &Tag::Byte(0)))
                    })
                })
            })
        })
    });
    let err = read_mcstructure(bytes.as_slice()).expect_err("the file is refused");
    assert_eq!(
        err.to_string(),
        held_too_much("structure.palette.default.block_position_data")
    );
}

#[test]
fn a_mcstructure_holds_none_of_a_palette_but_its_default() {
    let stone = one_stone();
    let bytes = bedrock(|root| {
        for (name, tag) in &stone.entries {
            let Tag::Compound(structure) = tag else {
                root.tag(name, tag)?;
                continue;
            };
            root.compound(name, |root| {
                for (name, tag) in &structure.entries {
                    let Tag::Compound(palettes) = tag else {
                        root.tag(name, tag)?;
                        continue;
                    };
                    root.compound(name, |root| {
                        for (name, tag) in &palettes.entries {
                            root.tag(name, tag)?;
                        }
                        root.compound("other", junk)
                    })?;
                }
                Ok(())
            })?;
        }
        Ok(())
    });
    let mut expected = Vec::new();
    cairn_lang_formats::bedrock_structure::write_mcstructure(&mut expected, &stone)
        .expect("the root writes");
    assert_eq!(
        read_mcstructure(bytes.as_slice()).expect("the other palette is skipped"),
        read_mcstructure(expected.as_slice()).expect("the stone reads")
    );
}

#[test]
fn a_litematic_is_refused_at_the_entity_that_takes_what_it_holds_past_the_limit() {
    let bytes = java(|root| {
        root.compound("Regions", |regions| {
            regions.compound("house", |region| {
                region.list("Entities", 10, 2, |list| {
                    list.compound(half)?;
                    list.compound(half)
                })
            })
        })
    });
    let err = read_litematic(bytes.as_slice()).expect_err("the file is refused");
    assert_eq!(err.to_string(), held_too_much("Regions.house.Entities[1]"));
}

#[test]
fn a_schem_is_refused_at_the_entity_that_takes_what_it_holds_past_the_limit() {
    let bytes = java(|root| {
        root.compound("Schematic", |schematic| {
            schematic.list("Entities", 10, 2, |list| {
                list.compound(half)?;
                list.compound(half)
            })
        })
    });
    let err = read_schem(bytes.as_slice()).expect_err("the file is refused");
    assert_eq!(err.to_string(), held_too_much("Schematic.Entities[1]"));
}

/// Writes `Entities`, whose one entity's tags' slots leave about 7 KB of [`MAX_HELD_NBT`].
fn entities(compound: &mut CompoundStream<'_, Vec<u8>>) -> Result<(), NbtIoError> {
    compound.list("Entities", 10, 1, |list| {
        list.compound(|entity| junk_of(entity, MAX_HELD_NBT / size_of::<Tag>() - 100))
    })
}

/// Writes a `Palette` of `keys` keys of 1,000 bytes each.
fn palette(compound: &mut CompoundStream<'_, Vec<u8>>, keys: usize) -> Result<(), NbtIoError> {
    compound.compound("Palette", |palette| {
        (0..keys).try_for_each(|key| {
            let index = i32::try_from(key).expect("a palette index");
            palette.tag(&format!("minecraft:{key:0>990}"), &Tag::Int(index))
        })
    })
}

#[test]
fn a_schem_is_refused_at_the_palette_whose_keys_take_what_it_holds_past_the_limit() {
    let v3 = |keys| {
        java(move |root| {
            root.compound("Schematic", |schematic| {
                entities(schematic)?;
                schematic.compound("Blocks", |blocks| palette(blocks, keys))
            })
        })
    };
    let v2 = |keys| {
        java(move |root| {
            entities(root)?;
            palette(root, keys)
        })
    };
    for (bytes, path) in [(v3(10), "Schematic.Blocks.Palette"), (v2(10), "Palette")] {
        let err = read_schem(bytes.as_slice()).expect_err("the file is refused");
        assert_eq!(err.to_string(), held_too_much(path));
    }
    for (bytes, version) in [(v3(2), "Schematic.Version"), (v2(2), "Version")] {
        let err = read_schem(bytes.as_slice()).expect_err("the file holds no version");
        assert_eq!(
            err.to_string(),
            format!("`{version}` is missing or is not an int"),
            "two keys fit"
        );
    }
}
