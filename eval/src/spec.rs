//! What a model is given to read: every English page under `spec/`, or the pages a run names in
//! their place, as `cairn docs` prints them, from the copy this checkout embeds.

use std::fmt::Write as _;

use cairn_lang_core::lock::HashHex;
use cairn_lang_docs::Page;
use thiserror::Error;

/// A page name this checkout embeds no page for.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("there is no page `{0}`; name one that `cairn docs` lists, such as `authoring`")]
pub struct UnknownPage(pub String);

/// The pages a run gives its model, joined as the system prompt carries them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecPages {
    text: String,
    count: usize,
}

impl SpecPages {
    /// The English specification pages this checkout embeds, in chapter order.
    #[must_use]
    pub fn embedded() -> Self {
        let pages: Vec<_> = cairn_lang_docs::pages()
            .iter()
            .filter(|page| page.path() == "spec" || page.path().starts_with("spec/"))
            .collect();
        Self::of(&pages)
    }

    /// The pages `names` names as `cairn docs` takes them, in that order.
    ///
    /// # Errors
    ///
    /// [`UnknownPage`] for the first name that is no page's.
    pub fn named<S: AsRef<str>>(names: &[S]) -> Result<Self, UnknownPage> {
        let pages: Result<Vec<_>, _> = names
            .iter()
            .map(AsRef::as_ref)
            .map(|name| cairn_lang_docs::page(name).ok_or_else(|| UnknownPage(name.to_owned())))
            .collect();
        Ok(Self::of(&pages?))
    }

    fn of(pages: &[&Page]) -> Self {
        let text = pages.iter().fold(String::new(), |mut text, page| {
            let _ = write!(
                text,
                "<page path=\"/{}/\">\n{}</page>\n",
                page.path(),
                page.document()
            );
            text
        });
        Self {
            text,
            count: pages.len(),
        }
    }

    /// The pages, each in a `<page>` element naming the path the site serves it at.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// How many pages there are.
    #[must_use]
    pub fn count(&self) -> usize {
        self.count
    }

    /// The sha256 of [`Self::text`], which a run record carries as `spec_pages`.
    #[must_use]
    pub fn hash(&self) -> HashHex {
        HashHex::from_bytes(self.text.as_bytes())
    }
}
