mod bind;
mod model;
mod visit;

use crate::analysis::symbols::ImportedSymbolFact;
pub(crate) use model::LexicalModule;
use std::path::Path;

pub(super) fn index_module(
    path: &Path,
    content: &str,
    tree: &tree_sitter::Tree,
    imports: &[ImportedSymbolFact],
) -> LexicalModule {
    let mut module = visit::collect(path, content, tree, imports);
    bind::resolve(&mut module);
    module
}
