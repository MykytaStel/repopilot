use super::super::types::SymbolImpact;
use crate::analysis::semantic::SymbolIndex;
use std::collections::BTreeSet;

pub(super) fn related_names<'a>(
    symbol: &'a SymbolImpact,
    indexes: impl IntoIterator<Item = &'a SymbolIndex>,
) -> BTreeSet<String> {
    let mut names = BTreeSet::from([symbol.name.clone()]);
    names.extend(symbol.export_name_before.iter().cloned());
    names.extend(symbol.export_name_after.iter().cloned());
    let declarations = symbol
        .before
        .iter()
        .chain(symbol.after.iter())
        .chain(symbol.before_candidates.iter())
        .chain(symbol.after_candidates.iter())
        .collect::<Vec<_>>();
    for index in indexes {
        for declaration in &declarations {
            let Some(surface) = index.modules.get(&declaration.module) else {
                continue;
            };
            names.extend(
                surface
                    .exports
                    .values()
                    .flatten()
                    .filter(|export| {
                        export.namespace == declaration.namespace
                            && export.local_name.as_deref().unwrap_or(&export.name)
                                == declaration.name
                    })
                    .map(|export| export.name.clone()),
            );
        }
    }
    names
}
