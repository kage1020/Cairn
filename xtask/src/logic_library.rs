//! What core's logic library says of each primitive: the word it is written with, and where that
//! word stands among its operands.

use std::collections::BTreeMap;

use syn::visit::Visit;

/// The file `impl LogicPrimitive` is read from.
pub const LIBRARY: &str = "crates/cairn-lang-core/src/logic_library.rs";

/// Where a primitive's word stands: between or before its operands, or before them in parentheses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Written {
    /// An infix or prefix primitive, such as `and` or `not`.
    Operator,
    /// A called or applied primitive, such as `mux(…)` or `delay(…, N)`.
    Callee,
}

/// What `impl LogicPrimitive` says of each variant: its word, and its notation's variant.
#[derive(Default)]
struct Library {
    names: BTreeMap<String, String>,
    notations: BTreeMap<String, String>,
}

impl<'ast> Visit<'ast> for Library {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let is_primitive = matches!(&*item.self_ty, syn::Type::Path(path)
            if path.path.segments.last().is_some_and(|last| last.ident == "LogicPrimitive"));
        if !is_primitive {
            return;
        }
        for impl_item in &item.items {
            let syn::ImplItem::Fn(function) = impl_item else {
                continue;
            };
            let into = match function.sig.ident.to_string().as_str() {
                "name" => &mut self.names,
                "notation" => &mut self.notations,
                _ => continue,
            };
            for arm in match_arms(&function.block) {
                let Some(value) = arm_value(&arm.body) else {
                    continue;
                };
                for variant in variants(&arm.pat) {
                    into.insert(variant, value.clone());
                }
            }
        }
    }
}

/// The arms of the `match` a function body ends with.
fn match_arms(block: &syn::Block) -> Vec<syn::Arm> {
    match block.stmts.last() {
        Some(syn::Stmt::Expr(syn::Expr::Match(found), None)) => found.arms.clone(),
        _ => Vec::new(),
    }
}

/// The `Self::X` variants an arm's pattern names.
fn variants(pattern: &syn::Pat) -> Vec<String> {
    match pattern {
        syn::Pat::Or(or) => or.cases.iter().flat_map(variants).collect(),
        syn::Pat::Path(path) => path
            .path
            .segments
            .last()
            .map(|last| vec![last.ident.to_string()])
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// A string literal an arm returns, or the variant of the `Notation` it builds.
fn arm_value(body: &syn::Expr) -> Option<String> {
    let path = match body {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(literal),
            ..
        }) => return Some(literal.value()),
        syn::Expr::Path(path) => &path.path,
        syn::Expr::Struct(built) => &built.path,
        syn::Expr::Call(call) => match &*call.func {
            syn::Expr::Path(path) => &path.path,
            _ => return None,
        },
        _ => return None,
    };
    path.segments.last().map(|last| last.ident.to_string())
}

/// Each primitive's word in `source`, the library's file, with where it is written.
///
/// # Errors
///
/// When `source` does not parse, names no primitive, or gives one no notation this reader knows.
pub fn primitives(source: &str) -> Result<BTreeMap<String, Written>, String> {
    let file = syn::parse_file(source).map_err(|error| error.to_string())?;
    let mut library = Library::default();
    library.visit_file(&file);
    if library.names.is_empty() {
        return Err("found no `LogicPrimitive::name` arms".to_owned());
    }
    library
        .names
        .iter()
        .map(|(variant, word)| {
            let written = match library.notations.get(variant).map(String::as_str) {
                Some("Infix" | "Prefix") => Written::Operator,
                Some("Call" | "Apply") => Written::Callee,
                Some(other) => {
                    return Err(format!(
                        "`LogicPrimitive::{variant}` has notation `{other}`, which xtask does \
                         not know where to highlight"
                    ));
                }
                None => {
                    return Err(format!(
                        "found no `LogicPrimitive::notation` arm for `{variant}`"
                    ));
                }
            };
            Ok((word.clone(), written))
        })
        .collect()
}
