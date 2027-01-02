//! A `site` as its lockfile lays it out: each part's structure file, and where it is placed
//! (`spec/components-editing-sites` "Placing a site").

use cairn_lang_core::SiteName;
use cairn_lang_core::ids::walkway_artifact_stem;
use cairn_lang_core::lock::Lockfile;

/// A site and its parts, in the order they are placed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteLayout {
    /// The site's name.
    pub site: SiteName,
    /// Its placements, then its walkways.
    pub parts: Vec<SitePart>,
}

/// A placement or a walkway of a site, as the structure file built for it is placed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SitePart {
    /// The file's name, without its extension.
    pub name: String,
    /// Where its low corner goes, from the site's origin.
    pub offset: [i32; 3],
    /// The blocks it spans on each axis.
    pub size: [u32; 3],
}

/// The sites `lock` records, in its order.
#[must_use]
pub fn site_layouts(lock: &Lockfile) -> Vec<SiteLayout> {
    // A placement's file writes air under its eaves, where a walkway between upper floors runs.
    let placements = lock.placements.iter().map(|placement| {
        let part = SitePart {
            name: placement.id.to_string(),
            offset: placement.origin,
            size: placement.dims,
        };
        (&placement.site, part)
    });
    let walkways = lock.walkways.iter().map(|walkway| {
        let part = SitePart {
            name: walkway_artifact_stem(&walkway.site, &walkway.from, &walkway.to),
            offset: walkway.origin,
            size: walkway.dims,
        };
        (&walkway.site, part)
    });
    let mut layouts: Vec<SiteLayout> = Vec::new();
    for (site, part) in placements.chain(walkways) {
        match layouts.iter_mut().find(|layout| layout.site == *site) {
            Some(layout) => layout.parts.push(part),
            None => layouts.push(SiteLayout {
                site: site.clone(),
                parts: vec![part],
            }),
        }
    }
    layouts
}

/// `offset` as the coordinates a command reads from where it is run: `~15 ~ ~-14`.
#[must_use]
pub fn relative_coordinates(offset: [i32; 3]) -> String {
    offset
        .map(|cells| match cells {
            0 => "~".to_owned(),
            cells => format!("~{cells}"),
        })
        .join(" ")
}

#[cfg(test)]
mod tests;
