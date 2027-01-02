//! The commands that build a compiled `site` in the game (`spec/components-editing-sites`
//! "Placing a site").

use std::path::Path;

use cairn_lang_core::Edition;
use cairn_lang_core::lock::Lockfile;
use cairn_lang_core::suggest::code_span;
use cairn_lang_formats::shell::shell_argument;
use cairn_lang_formats::site_layout::{SitePart, relative_coordinates, site_layouts};
use cairn_lang_formats::world::{DEFAULT_NAMESPACE, Namespace, StructureId, place_template};

/// Print, for each site `lockfile` records, the commands that place its structure files, and on
/// Java the run of `cairn install` that puts them in a function.
pub(crate) fn report_site_commands(lockfile: &Lockfile, lock_path: &Path) {
    let edition = lockfile.target.edition;
    for layout in site_layouts(lockfile) {
        let installed = match edition {
            Edition::Java => "once `cairn install` has put its files in a world",
            Edition::Bedrock => "once its files are in a behavior pack's `structures` folder",
        };
        outln!(
            "to build the site `{}`, run these in order from one spot, {installed}:",
            layout.site,
        );
        for part in &layout.parts {
            outln!("  {}", command(part, edition));
        }
        if edition == Edition::Java
            && let Some(lock) = shell_argument(lock_path)
        {
            outln!(
                "or install them with {}, which writes one function that runs them all",
                code_span(&format!("--lock {lock}")),
            );
        }
    }
}

/// The command that places `part`, or where it goes when its name is no id the game loads.
fn command(part: &SitePart, edition: Edition) -> String {
    let at = relative_coordinates(part.offset);
    match edition {
        Edition::Bedrock => format!("/structure load \"mystructure:{}\" {at}", part.name),
        Edition::Java => {
            let namespace = Namespace::new(DEFAULT_NAMESPACE).expect("the game's own namespace");
            StructureId::new(&namespace, &part.name).map_or_else(
                |_| format!("`{}.nbt` at {at}, under a name the game loads", part.name),
                |id| format!("/{}", place_template(&id, part.offset)),
            )
        }
    }
}
