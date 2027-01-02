//! `cairn install --lock`: the function that places a site, from the positions its lock records
//! (`spec/versioning-editions` "Cross-version application").

use std::path::Path;

use cairn_lang_core::ids::shown_text;
use cairn_lang_core::lock::LockfileRead;
use cairn_lang_core::suggest::{candidate_list, code_span};
use cairn_lang_formats::site_layout::{SiteLayout, SitePart, site_layouts};
use cairn_lang_formats::world::{
    DATA_PACK, IdPart, Namespace, StructureId, StructureIdError, data_pack_meta, function_file,
    read_structure_size, site_function,
};

use super::{
    Entry, NOT_LOCATED, Planned, REFUSED, World, check_target, id_span, name_for, rule_broken,
    suggested,
};
use crate::cli::InstallArgs;
use crate::report::path_span;
use crate::staging::Kind;

/// The function of each site the lock at `lock` records, led by the data pack that holds them
/// where the world has none, checked as the structure files in `checked` are.
///
/// # Errors
///
/// The exit code the refusals reported earn.
pub(super) fn check_sites(
    lock: &Path,
    checked: &[Result<Planned, u8>],
    namespace: Option<&Namespace>,
    args: &InstallArgs,
    world: &World<'_>,
) -> Result<Vec<Planned>, u8> {
    let layouts = read_layouts(lock)?;
    let functions: Vec<Option<Planned>> = layouts
        .iter()
        .map(|layout| {
            let ids = part_ids(layout, lock, checked, args);
            let id = checked_function_id(layout, namespace, args);
            let (id, ids) = (id?, ids?);
            check_function(layout, id, &ids, args, world)
        })
        .collect();
    let functions: Vec<Planned> = functions
        .into_iter()
        .collect::<Option<_>>()
        .ok_or(REFUSED)?;
    let pack = check_data_pack(args, world)?;
    Ok(pack.into_iter().chain(functions).collect())
}

/// How to run each function among `planned`, now that it is installed.
pub(super) fn report_functions(planned: &[Planned]) {
    for plan in planned {
        if let Entry::Function(id) = &plan.entry {
            outln!("run `/reload` in the game, then `/function {id}` where the site is to stand");
        }
    }
}

/// The sites the lock at `lock` records, at least one.
fn read_layouts(lock: &Path) -> Result<Vec<SiteLayout>, u8> {
    let shown = path_span(lock);
    let (why, code) = match LockfileRead::from_path(lock) {
        Ok(Some(LockfileRead::Valid(lockfile))) => {
            let layouts = site_layouts(&lockfile);
            if layouts.is_empty() {
                errln!("error: `--lock` places a `site`, and {shown} records none");
                errln!("  fix: leave `--lock` out, and place each structure by its own id");
                return Err(NOT_LOCATED);
            }
            return Ok(layouts);
        }
        Ok(Some(LockfileRead::RefusedIdentifier(refused))) => (
            format!("records a name this build refuses: {}", refused.error),
            REFUSED,
        ),
        Ok(Some(LockfileRead::NewerSchema { found, supported })) => (
            format!(
                "is of schema version {found}, which a newer Cairn writes, and this build reads \
                 {supported}"
            ),
            REFUSED,
        ),
        Ok(Some(LockfileRead::Invalid(err))) => (format!("is no lockfile: {err}"), REFUSED),
        Ok(None) => ("is not there".to_owned(), NOT_LOCATED),
        Err(err) => (format!("cannot be read: {err}"), REFUSED),
    };
    errln!("error[E_LOCK_UNREADABLE]: {shown} {why}");
    errln!(
        "  fix: compile the source again with this `cairn`, and name the lockfile it writes with \
         the structure files"
    );
    Err(code)
}

/// The id each part of `layout` installs under, `None` once a file the run lacks or one of
/// another size is reported, or where a file's own check refused it.
fn part_ids(
    layout: &SiteLayout,
    lock: &Path,
    checked: &[Result<Planned, u8>],
    args: &InstallArgs,
) -> Option<Vec<StructureId>> {
    let stems: Vec<String> = args
        .structures
        .iter()
        .map(|path| name_for(path, None))
        .collect();
    let file_of = |part: &SitePart| stems.iter().position(|stem| *stem == part.name);
    let missing: Vec<String> = layout
        .parts
        .iter()
        .filter(|part| file_of(part).is_none())
        .map(|part| format!("{}.nbt", part.name))
        .collect();
    if !missing.is_empty() {
        errln!(
            "error[E_SITE_FILE_MISMATCH]: {} lays the site `{}` out from {} structure files, and \
             the run is given no {}",
            path_span(lock),
            layout.site,
            layout.parts.len(),
            candidate_list(&missing),
        );
        errln!("  fix: name every `.nbt` the compile wrote for the site");
    }
    let ids: Vec<Option<StructureId>> = layout
        .parts
        .iter()
        .map(|part| {
            let at = file_of(part)?;
            let plan = checked[at].as_ref().ok()?;
            let Entry::Structure(id) = &plan.entry else {
                return None;
            };
            is_laid_out(part, &args.structures[at], &plan.bytes, lock).then(|| id.clone())
        })
        .collect();
    ids.into_iter().collect()
}

/// Whether the structure file `bytes`, read from `path`, spans the blocks `lock` lays `part` out
/// by, reporting one that does not.
fn is_laid_out(part: &SitePart, path: &Path, bytes: &[u8], lock: &Path) -> bool {
    let recorded = part.size.map(i64::from);
    let size = read_structure_size(bytes)
        .ok()
        .flatten()
        .map(|size| size.map(i64::from));
    if size == Some(recorded) {
        return true;
    }
    let spanned = |[x, y, z]: [i64; 3]| format!("{x}x{y}x{z}");
    errln!(
        "error[E_SITE_FILE_MISMATCH]: {} {}, and {} lays the site out for one of {} blocks",
        path_span(path),
        size.map_or_else(
            || "has no size".to_owned(),
            |size| format!("is {} blocks", spanned(size)),
        ),
        path_span(lock),
        spanned(recorded),
    );
    errln!(
        "  fix: compile the source again, which writes the lockfile and the structure files \
         together, and install those"
    );
    false
}

/// The id of the function that places `layout`, `None` once a refusal of its name is reported, or
/// where the namespace is refused.
fn checked_function_id(
    layout: &SiteLayout,
    namespace: Option<&Namespace>,
    args: &InstallArgs,
) -> Option<StructureId> {
    let site = layout.site.as_str();
    StructureId::new(namespace?, site)
        .inspect_err(|err| report_invalid_site(site, args, err))
        .ok()
}

fn report_invalid_site(site: &str, args: &InstallArgs, err: &StructureIdError) {
    errln!(
        "error[E_INVALID_STRUCTURE_ID]: the site `{}` would install as the function {}, which the \
         game does not load: {err}",
        shown_text(site),
        id_span(args, site),
    );
    errln!("  note: {}", rule_broken(err));
    let renamed = suggested(IdPart::Name, site)
        .map_or_else(String::new, |name| format!(" to {}", code_span(&name)));
    errln!("  fix: rename the site{renamed} in the source, and compile it again");
}

/// The function `id` that places `layout`, checked against the world.
fn check_function(
    layout: &SiteLayout,
    id: StructureId,
    parts: &[StructureId],
    args: &InstallArgs,
    world: &World<'_>,
) -> Option<Planned> {
    let target = function_file(world.path, &world.version, &id);
    let installs = format!(
        "the site `{}` would install as the function `{id}`",
        layout.site
    );
    let replacing = check_target(&installs, Kind::Function, &target, args)?;
    Some(Planned {
        bytes: site_function(layout, parts).into_bytes(),
        entry: Entry::Function(id),
        target,
        replacing,
    })
}

/// The data pack that holds the functions, `None` where the world has one.
fn check_data_pack(args: &InstallArgs, world: &World<'_>) -> Result<Option<Planned>, u8> {
    let (target, meta) = data_pack_meta(world.path, &world.version);
    if target.is_file() {
        return Ok(None);
    }
    let installs = format!("the functions would install in the data pack `{DATA_PACK}`");
    let replacing = check_target(&installs, Kind::DataPack, &target, args).ok_or(REFUSED)?;
    Ok(Some(Planned {
        entry: Entry::DataPack,
        bytes: meta.into_bytes(),
        target,
        replacing,
    }))
}
