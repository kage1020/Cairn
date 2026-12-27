//! Every shipped example that builds, written in each format of its edition, imported, and the
//! import compiled for the same target: it builds the blocks the file holds, but for each block a
//! Bedrock import reports it writes by its id alone, and the voxel diff finds no cell of the file
//! that it or the example builds otherwise.

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockArray, BlockArrayIr, BlockState, Dims};
use cairn_lang_core::transliterate::WrittenBody;
use cairn_lang_core::voxel_diff::{Metrics, compare};
use cairn_lang_formats::bedrock_structure::{
    ReadBack, prepare_mcstructure, read_back, read_mcstructure,
};
use cairn_lang_formats::diff_blocks::diff_blocks;
use cairn_lang_formats::import::{
    ImportFormat, LossKind, RawImport, SemanticLoss, decode_structure, import_raw,
};
use cairn_lang_formats::java_structure::{prepare_structure, read_structure};
use cairn_lang_formats::litematic::{litematic_files, prepare_litematic, read_litematic};
use cairn_lang_formats::registry::builtin_pack;
use cairn_lang_formats::schem::{prepare_schem, read_schem, schem_files};

use cairn_lang_nbt::tag::Compound;

use crate::common::{
    BedrockCell, admitted_versions, bedrock_cells, compile_source, examples, examples_dir, latest,
    states_for,
};

/// One structure file an example writes: its name, its bytes, and the arrays it holds in order
/// with the `structures` key of each.
struct Written<'a> {
    name: String,
    bytes: Vec<u8>,
    arrays: Vec<&'a BlockArray>,
    scopes: Vec<&'a str>,
}

/// What a file saved at `version` says of it: its `DataVersion` on Java, its block version on
/// Bedrock, which several releases share.
fn stamp_key(edition: Edition, version: &str) -> Option<i32> {
    let row = builtin_pack(edition)
        .targetable()
        .into_iter()
        .find(|row| row.mc_version == version)?;
    match edition {
        Edition::Java => Some(row.data_version),
        Edition::Bedrock => row.block_version,
    }
}

/// Each file `arrays` writes in `format` at `version`.
fn written<'a>(ir: &'a BlockArrayIr, format: ImportFormat, version: &str) -> Vec<Written<'a>> {
    let pack = builtin_pack(format.edition());
    match format {
        ImportFormat::Nbt => {
            let target = pack.resolve_java_target(version).expect("a shipped target");
            ir.structures
                .iter()
                .map(|(scope, array)| {
                    let mut bytes = Vec::new();
                    prepare_structure(array, &target)
                        .expect("the array prepares")
                        .write_gzip(&mut bytes)
                        .expect("the file writes");
                    Written {
                        name: format!("{}.nbt", ir.artifact_stem(scope)),
                        bytes,
                        arrays: vec![array],
                        scopes: vec![scope],
                    }
                })
                .collect()
        }
        ImportFormat::Litematic => {
            let target = pack.resolve_java_target(version).expect("a shipped target");
            litematic_files(ir)
                .into_iter()
                .map(|file| {
                    let name = format!("{}.litematic", file.stem);
                    let arrays = file.regions.iter().map(|r| r.block_array).collect();
                    let scopes = file.regions.iter().map(|r| r.scope).collect();
                    let mut bytes = Vec::new();
                    prepare_litematic(file, &target)
                        .expect("the file prepares")
                        .write_gzip(&mut bytes)
                        .expect("the file writes");
                    Written {
                        name,
                        bytes,
                        arrays,
                        scopes,
                    }
                })
                .collect()
        }
        ImportFormat::Schem => {
            let target = pack.resolve_java_target(version).expect("a shipped target");
            schem_files(ir)
                .into_iter()
                .map(|file| {
                    let name = format!("{}.schem", file.stem);
                    let arrays = vec![file.block_array];
                    let scopes = vec![file.scope];
                    let mut bytes = Vec::new();
                    prepare_schem(file, &target)
                        .expect("the file prepares")
                        .write_gzip(&mut bytes)
                        .expect("the file writes");
                    Written {
                        name,
                        bytes,
                        arrays,
                        scopes,
                    }
                })
                .collect()
        }
        ImportFormat::Mcstructure => ir
            .structures
            .iter()
            .map(|(scope, array)| Written {
                name: format!("{}.mcstructure", ir.artifact_stem(scope)),
                bytes: mcstructure_bytes(array, version),
                arrays: vec![array],
                scopes: vec![scope],
            })
            .collect(),
    }
}

fn mcstructure_bytes(array: &BlockArray, version: &str) -> Vec<u8> {
    let target = builtin_pack(Edition::Bedrock)
        .resolve_bedrock_target(version)
        .expect("a shipped target");
    let (prepared, _) =
        prepare_mcstructure(array, &target, &states_for(&target)).expect("the array prepares");
    let mut bytes = Vec::new();
    prepared.write(&mut bytes).expect("the file writes");
    bytes
}

/// The chunks a body was written as, each with its array where the import compiles and where
/// its `(0, 0, 0)` cell lies in the body.
fn rebuilt<'a>(ir: &'a BlockArrayIr, body: &WrittenBody) -> Vec<(&'a BlockArray, (u32, u32, u32))> {
    if body.chunks.is_empty() {
        let key = format!("struct::{}", body.name);
        return vec![(&ir.structures[&key], (0, 0, 0))];
    }
    body.chunks
        .iter()
        .map(|chunk| {
            let key = format!("site::{}::{chunk}", body.name);
            let at =
                |axis: i32| u32::try_from(axis).expect("a chunk stands past the site's corner");
            let (x, y, z) = ir.placements[&key].origin;
            (&ir.structures[&key], (at(x), at(y), at(z)))
        })
        .collect()
}

/// A chunk's cells, its extents, and where its `(0, 0, 0)` cell lies in its body.
struct Part<T> {
    cells: Vec<T>,
    dims: Dims,
    at: (u32, u32, u32),
}

/// Each cell of `dims` filled from `parts`, each at its offset, `None` where none lies.
fn assembled<T: Clone>(dims: Dims, parts: &[Part<T>]) -> Vec<Option<T>> {
    let mut out = vec![None; dims.volume()];
    for Part {
        cells,
        dims: part,
        at: (ox, oy, oz),
    } in parts
    {
        for (i, cell) in cells.iter().enumerate() {
            let (x, y, z) = part.position(i).expect("a cell of the part");
            let at = dims
                .index(ox + x, oy + y, oz + z)
                .expect("a part lies inside its body");
            out[at] = Some(cell.clone());
        }
    }
    out
}

/// What an import reads back of the `.mcstructure` files `ir` saves as at bedrock `version`, with
/// every entity dropped: an item frame's is read back as the block in its cell, where the writer
/// would refuse it, and no other entity writes a cell.
fn read_back_at(ir: &BlockArrayIr, version: &str) -> ReadBack {
    let target = builtin_pack(Edition::Bedrock)
        .resolve_bedrock_target(version)
        .expect("a shipped target");
    let mut back = read_back(ir, &target);
    for array in back.block_ir.structures.values_mut() {
        array.entities.clear();
    }
    back
}

/// `state` as a state literal writes it.
fn spelled(state: &BlockState) -> String {
    if state.properties.is_empty() {
        state.id.clone()
    } else {
        format!("{}[{}]", state.id, state.properties_text())
    }
}

/// Whether `cell` holds an item frame's block.
fn is_frame((block, _): &BedrockCell) -> bool {
    block.as_ref().is_some_and(|(name, _)| {
        matches!(name.as_str(), "minecraft:frame" | "minecraft:glow_frame")
    })
}

/// Check that `parts`, the import of `array` saved at bedrock `version`, build what the file of
/// `held`, its read-back, holds, and that each cell where that file differs from `array`'s holds
/// an item frame or a block `back` reports it reads by its id alone.
fn imports_as_read_back(
    label: &str,
    array: &BlockArray,
    held: &BlockArray,
    parts: &[(&BlockArray, (u32, u32, u32))],
    back: &ReadBack,
    version: &str,
) {
    let read = |array: &BlockArray| {
        let bytes = mcstructure_bytes(array, version);
        let volume = read_mcstructure(bytes.as_slice())
            .expect("the file reads back")
            .volume;
        bedrock_cells(&volume)
            .into_iter()
            .map(void_as_air)
            .collect::<Vec<_>>()
    };
    let parts: Vec<_> = parts
        .iter()
        .map(|(part, at)| Part {
            cells: read(part),
            dims: part.dims,
            at: *at,
        })
        .collect();
    let held = read(held);
    assert_eq!(
        assembled(array.dims, &parts),
        held.iter().cloned().map(Some).collect::<Vec<_>>(),
        "{label}"
    );
    let file = read(array);
    for ((at, (cell, read_as)), built) in file.iter().zip(&held).enumerate().zip(states(array)) {
        let by_id = || {
            back.by_id_alone
                .iter()
                .any(|read| read.blocks.contains(&spelled(&built)))
        };
        assert!(
            cell == read_as || (built.is_air() && is_frame(read_as)) || by_id(),
            "{label}: cell {at} holds {cell:?}, which the import reads back as {read_as:?} and \
             reports no loss of"
        );
    }
}

fn states(array: &BlockArray) -> Vec<BlockState> {
    array
        .voxels
        .iter()
        .map(|slot| array.palette.entries[usize::from(slot.0)].clone())
        .collect()
}

/// `array`'s cells as an import of it in `format` builds them: a `.nbt` leaves a structure void
/// out, so its import writes air there, while a `.litematic` and a `.schem` keep the block.
fn imported_states(array: &BlockArray, format: ImportFormat) -> Vec<BlockState> {
    states(array)
        .into_iter()
        .map(|state| {
            if format == ImportFormat::Nbt && state.is_structure_void() {
                BlockState::air()
            } else {
                state
            }
        })
        .collect()
}

/// `cell` as an import builds it: a structure void, `-1` in the first layer, as air.
fn void_as_air((block, liquid): BedrockCell) -> BedrockCell {
    let block = block.or_else(|| Some((BlockState::AIR_ID.to_owned(), Compound::new())));
    (block, liquid)
}

/// The import of `file`, failing with its name.
fn imported(file: &Written<'_>, format: ImportFormat) -> RawImport {
    import_raw(file.bytes.as_slice(), format, &file.name)
        .unwrap_or_else(|error| panic!("{} does not import: {error}", file.name))
}

/// Whether `file`, read back in `format`, holds a block entity.
fn holds_block_entities(file: &Written<'_>, format: ImportFormat) -> bool {
    let bytes = file.bytes.as_slice();
    match format {
        ImportFormat::Nbt => !read_structure(bytes)
            .expect("a written file reads back")
            .volume
            .block_entities()
            .is_empty(),
        ImportFormat::Litematic => read_litematic(bytes)
            .expect("a written file reads back")
            .regions
            .iter()
            .any(|region| !region.volume.block_entities().is_empty()),
        ImportFormat::Schem => !read_schem(bytes)
            .expect("a written file reads back")
            .volume
            .block_entities()
            .is_empty(),
        ImportFormat::Mcstructure => !read_mcstructure(bytes)
            .expect("a written file reads back")
            .volume
            .block_entities()
            .is_empty(),
    }
}

/// Whether the decoded `file` reports its block entities lost exactly when it holds some.
fn block_entities_reported(import: &RawImport, file: &Written<'_>, format: ImportFormat) -> bool {
    let held = holds_block_entities(file, format);
    let reported = import
        .decoded
        .losses
        .iter()
        .any(|loss| loss.kind == LossKind::BlockEntities);
    held == reported
}

#[test]
fn every_example_that_builds_imports_to_a_source_that_builds_the_same_blocks() {
    let mut unbuilt: Vec<(String, Edition, String)> = Vec::new();
    let mut by_id_alone: Vec<(String, String, String)> = Vec::new();
    let mut compared = 0;
    for (name, source) in examples() {
        for edition in [Edition::Java, Edition::Bedrock] {
            let versions = admitted_versions(builtin_pack(edition), &source, edition);
            if versions.is_empty() {
                unbuilt.push((name.clone(), edition, "no admitted version".to_owned()));
            }
            for version in versions {
                let Ok(ir) = compile_source(&source, edition, &version) else {
                    unbuilt.push((name.clone(), edition, version));
                    continue;
                };
                let back = (edition == Edition::Bedrock).then(|| read_back_at(&ir, &version));
                if let Some(back) = &back {
                    by_id_alone.extend(
                        back.by_id_alone
                            .iter()
                            .flat_map(|read| &read.blocks)
                            .map(|block| (name.clone(), version.clone(), block.clone())),
                    );
                }
                let formats: &[ImportFormat] = match edition {
                    Edition::Java => &[
                        ImportFormat::Nbt,
                        ImportFormat::Litematic,
                        ImportFormat::Schem,
                    ],
                    Edition::Bedrock => &[ImportFormat::Mcstructure],
                };
                for &format in formats {
                    for file in written(&ir, format, &version) {
                        let import = imported(&file, format);
                        let label = format!("{name} as {} at {edition} {version}", file.name);
                        assert_eq!(
                            stamp_key(edition, import.decoded.stamp.mc_version()),
                            stamp_key(edition, &version),
                            "{label}"
                        );
                        assert!(block_entities_reported(&import, &file, format), "{label}");
                        let built =
                            compile_source(&import.transliteration.source, edition, &version)
                                .unwrap_or_else(|codes| {
                                    panic!("{label}: the import refuses {codes:?}")
                                });
                        let bodies = &import.transliteration.bodies;
                        assert_eq!(bodies.len(), file.arrays.len(), "{label}");
                        compared += 1;
                        for ((body, array), scope) in
                            bodies.iter().zip(&file.arrays).zip(&file.scopes)
                        {
                            let parts = rebuilt(&built, body);
                            if edition == Edition::Java {
                                let parts: Vec<_> = parts
                                    .iter()
                                    .map(|(part, at)| Part {
                                        cells: states(part),
                                        dims: part.dims,
                                        at: *at,
                                    })
                                    .collect();
                                assert_eq!(
                                    assembled(array.dims, &parts),
                                    imported_states(array, format)
                                        .into_iter()
                                        .map(Some)
                                        .collect::<Vec<_>>(),
                                    "{label}: `{}`",
                                    body.name
                                );
                            } else {
                                let back = back.as_ref().expect("a Bedrock build is read back");
                                let label = format!("{label}: `{}`", body.name);
                                let held = &back.block_ir.structures[*scope];
                                imports_as_read_back(&label, array, held, &parts, back, &version);
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(unbuilt, Vec::<(String, Edition, String)>::new());
    assert!(compared > 0, "no file was compared");
    // A raw block cannot name the state that picks one kind of stone bricks out of 1.21.0's
    // `stonebrick`, so the import writes it bare, as it does any `@stone_bricks` there.
    assert_eq!(
        by_id_alone,
        [
            (
                "control-room.crn".to_owned(),
                "1.21.0".to_owned(),
                "minecraft:stone_bricks".to_owned()
            ),
            (
                "farmstead.crn".to_owned(),
                "1.21.0".to_owned(),
                "minecraft:stone_bricks".to_owned()
            ),
            (
                "garden.crn".to_owned(),
                "1.21.0".to_owned(),
                "minecraft:mossy_stone_bricks".to_owned()
            ),
            (
                "garden.crn".to_owned(),
                "1.21.0".to_owned(),
                "minecraft:stone_bricks".to_owned()
            ),
            (
                "vault.crn".to_owned(),
                "1.21.0".to_owned(),
                "minecraft:stone_bricks".to_owned()
            ),
            (
                "watchtower.crn".to_owned(),
                "1.21.0".to_owned(),
                "minecraft:chiseled_stone_bricks".to_owned()
            ),
            (
                "watchtower.crn".to_owned(),
                "1.21.0".to_owned(),
                "minecraft:stone_bricks".to_owned()
            ),
        ],
    );
}

#[test]
fn every_structure_file_an_example_writes_agrees_at_every_cell_with_its_import_and_its_source() {
    let mut compared = 0;
    for (name, source) in examples() {
        for edition in [Edition::Java, Edition::Bedrock] {
            for version in admitted_versions(builtin_pack(edition), &source, edition) {
                let Ok(ir) = compile_source(&source, edition, &version) else {
                    continue;
                };
                let formats: &[ImportFormat] = match edition {
                    Edition::Java => &[
                        ImportFormat::Nbt,
                        ImportFormat::Litematic,
                        ImportFormat::Schem,
                    ],
                    Edition::Bedrock => &[ImportFormat::Mcstructure],
                };
                for &format in formats {
                    for file in written(&ir, format, &version) {
                        let import = imported(&file, format);
                        let label = format!("{name} as {} at {edition} {version}", file.name);
                        let lifted =
                            compile_source(&import.transliteration.source, edition, &version)
                                .unwrap_or_else(|codes| {
                                    panic!("{label}: the import refuses {codes:?}")
                                });
                        let counts =
                            compare(import.decoded.compared_bodies().as_bodies(), &lifted).counts;
                        assert_eq!(
                            counts.metrics(),
                            Metrics {
                                block_iou: 1.0,
                                state_accuracy: 1.0,
                                residual_ratio: 1.0,
                            },
                            "{label}: the import"
                        );
                        // A file holds one struct, one site or one of a site's arrays: one body.
                        let mut held = ir.clone();
                        held.structures
                            .retain(|scope, _| file.scopes.contains(&scope.as_str()));
                        if edition == Edition::Bedrock {
                            let target = builtin_pack(edition)
                                .resolve_bedrock_target(&version)
                                .expect("a shipped target");
                            held = read_back(&held, &target).block_ir;
                        }
                        let comparison =
                            compare(import.decoded.compared_bodies().as_bodies(), &held);
                        let metrics = comparison.counts.metrics();
                        assert_eq!(
                            (
                                comparison.bodies.len(),
                                metrics.block_iou,
                                metrics.state_accuracy
                            ),
                            (1, 1.0, 1.0),
                            "{label}: the source"
                        );
                        compared += 1;
                    }
                }
            }
        }
    }
    assert!(compared > 0, "no file was compared");
}

#[test]
fn a_site_written_as_one_litematic_compares_with_the_site_as_one_body_named_after_the_file() {
    let path = examples_dir().join("l-walkway.crn");
    let source = std::fs::read_to_string(&path).expect("the example reads");
    let version = latest(Edition::Java);
    let ir = compile_source(&source, Edition::Java, version).expect("the example compiles");
    let [file] = written(&ir, ImportFormat::Litematic, version)
        .try_into()
        .unwrap_or_else(|files: Vec<Written<'_>>| panic!("{} files", files.len()));
    let import = imported(&file, ImportFormat::Litematic);
    assert_eq!(
        import.decoded.units.len(),
        4,
        "three placements and a walkway"
    );
    let comparison = compare(import.decoded.compared_bodies().as_bodies(), &ir);
    let pairs: Vec<_> = comparison
        .bodies
        .iter()
        .map(|body| (body.structure.as_deref(), body.source.as_deref()))
        .collect();
    assert_eq!(pairs, [(Some("duo"), Some("duo"))]);
    assert_eq!(
        comparison.counts.metrics(),
        Metrics {
            block_iou: 1.0,
            state_accuracy: 1.0,
            residual_ratio: 0.0,
        }
    );
}

/// `l-walkway.crn` with its placements 50 apart, so its walkway's box is wider and deeper than a
/// chunk and the chunk off the L holds structure voids alone.
#[test]
fn a_walkway_chunk_of_structure_voids_alone_is_left_out_of_its_import_and_reported_lost() {
    let source = std::fs::read_to_string(examples_dir().join("l-walkway.crn"))
        .expect("the example reads")
        .replace("gap=10", "gap=50");
    let version = latest(Edition::Java);
    let ir = compile_source(&source, Edition::Java, version).expect("the source compiles");
    let walkway = "duo_walkway_home1_entry_home3_side_entry";
    for format in [ImportFormat::Litematic, ImportFormat::Schem] {
        let files = written(&ir, format, version);
        let file = files
            .iter()
            .find(|file| {
                file.scopes
                    .iter()
                    .any(|scope| scope.starts_with("walkway::"))
            })
            .expect("a file holds the walkway");
        let left_out: Vec<SemanticLoss> = imported(file, format)
            .decoded
            .losses
            .into_iter()
            .filter(|loss| loss.kind == LossKind::AirOnly)
            .collect();
        assert_eq!(
            left_out,
            [SemanticLoss {
                unit: Some(walkway.to_owned()),
                kind: LossKind::AirOnly,
                what: format!(
                    "its chunk `{walkway}_x0_z0` holds no block other than `minecraft:air` and \
                     `minecraft:structure_void`, and a scope that lowers to those alone does not \
                     build (`E_PARTIAL_BUILD`), so it is not written; the `site` places each \
                     other chunk where it stands"
                ),
            }],
            "{format:?}"
        );
    }
}

#[test]
fn a_block_entity_a_raw_block_writes_with_no_id_is_imported_under_its_blocks_id_and_diffs_clean() {
    let source = "struct barrel size=1x1\n  @edition bedrock\n    raw_block mat=minecraft:barrel at=0,0,0 \
                  nbt={Items:[]}\n  @edition java\n    raw_block mat=minecraft:barrel at=0,0,0 \
                  nbt={Items:[]}\n";
    let lost = SemanticLoss {
        unit: Some("barrel".to_owned()),
        kind: LossKind::BlockEntities,
        what: "1 block entity is not written, since an import writes no block entity data, such \
               as a chest's contents or a command block's command: 1 `minecraft:barrel`"
            .to_owned(),
    };
    let mut compared = Vec::new();
    for (edition, formats) in [
        (
            Edition::Java,
            &[ImportFormat::Nbt, ImportFormat::Litematic][..],
        ),
        (Edition::Bedrock, &[ImportFormat::Mcstructure][..]),
    ] {
        let version = latest(edition);
        let ir = compile_source(source, edition, version).expect("the source builds");
        for &format in formats {
            for file in written(&ir, format, version) {
                let import = imported(&file, format);
                let decoded = decode_structure(file.bytes.as_slice(), format, &file.name)
                    .expect("the file decodes");
                let run = diff_blocks(source, &decoded);
                let metrics = run
                    .outcome
                    .map(|compared| compared.document.report.metrics)
                    .map_err(|refusal| refusal.messages().to_vec());
                compared.push((
                    file.name.clone(),
                    import.decoded.losses[1..].to_vec(),
                    metrics,
                ));
            }
        }
    }
    let agreeing = Metrics {
        block_iou: 1.0,
        state_accuracy: 1.0,
        residual_ratio: 1.0,
    };
    assert_eq!(
        compared,
        ["barrel.nbt", "barrel.litematic", "barrel.mcstructure"].map(|name| (
            name.to_owned(),
            vec![lost.clone()],
            Ok(agreeing)
        ))
    );
}

/// The source after its header, each member's `origin=imported` dropped.
fn members(import: &RawImport) -> String {
    let source = &import.transliteration.source;
    let at = source
        .find("\nstruct ")
        .expect("the import writes a struct")
        + 1;
    source[at..].replace(" origin=imported", "")
}

#[test]
fn a_raw_block_written_without_its_connection_states_imports_at_their_defaults() {
    let source = "struct row size=11x1\n  \
                    raw_repeat count=6 step=2,0,0\n    \
                      raw_block mat=minecraft:stone at=0,0,0\n  \
                    raw_block mat=minecraft:glass_pane at=1,0,0\n  \
                    raw_block mat=minecraft:oak_fence at=3,0,0\n  \
                    raw_block mat=minecraft:cobblestone_wall at=5,0,0\n  \
                    raw_block mat=minecraft:redstone_wire at=7,0,0\n  \
                    raw_block mat=minecraft:chest at=9,0,0\n";
    let agreeing = Metrics {
        block_iou: 1.0,
        state_accuracy: 1.0,
        residual_ratio: 1.0,
    };
    let expected = "struct row size=11x1\n  \
                      raw_repeat count=6 step=2,0,0\n    \
                        raw_block mat=minecraft:stone at=0,0,0\n  \
                      raw_block mat=minecraft:glass_pane[east=false,north=false,south=false,\
                      west=false] at=1,0,0\n  \
                      raw_block mat=minecraft:oak_fence[east=false,north=false,south=false,\
                      west=false] at=3,0,0\n  \
                      raw_block mat=minecraft:cobblestone_wall[east=none,north=none,south=none,\
                      up=true,west=none] at=5,0,0\n  \
                      raw_block mat=minecraft:redstone_wire[east=none,north=none,south=none,\
                      west=none] at=7,0,0\n  \
                      raw_block mat=minecraft:chest at=9,0,0\n";
    for version in admitted_versions(builtin_pack(Edition::Java), source, Edition::Java) {
        let ir = compile_source(source, Edition::Java, &version).expect("the source builds");
        for format in [
            ImportFormat::Nbt,
            ImportFormat::Litematic,
            ImportFormat::Schem,
        ] {
            for file in written(&ir, format, &version) {
                let import = imported(&file, format);
                assert_eq!(members(&import), expected, "{} at {version}", file.name);
                let run = diff_blocks(&import.transliteration.source, &import.decoded);
                let metrics = run
                    .outcome
                    .map(|compared| compared.document.report.metrics)
                    .map_err(|refusal| refusal.messages().to_vec());
                assert_eq!(metrics, Ok(agreeing), "{} at {version}", file.name);
            }
        }
    }
}
