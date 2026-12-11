use super::super::types::{CoverageLimitEntry, SymbolCallSite, SymbolCoverageLimit, SymbolImpact};
use crate::analysis::semantic::{
    LexicalCoverage, LocalResolution, LocalUnresolvedReason, ModuleCoverage, SymbolIndex,
};
use std::collections::BTreeSet;
use std::path::PathBuf;

pub(super) fn normalize_symbols(symbols: &mut [SymbolImpact]) {
    for symbol in symbols {
        sort_calls(&mut symbol.callers_before);
        sort_calls(&mut symbol.callers_after);
        sort_calls(&mut symbol.tests_before);
        sort_calls(&mut symbol.tests_after);
        symbol.unresolved.sort_by(|left, right| {
            left.path
                .cmp(&right.path)
                .then(left.line.cmp(&right.line))
                .then(left.callee.cmp(&right.callee))
                .then(left.reason.cmp(&right.reason))
        });
        symbol.unresolved.dedup();
    }
}

fn sort_calls(calls: &mut Vec<SymbolCallSite>) {
    calls.sort_by(|left, right| {
        left.path
            .cmp(&right.path)
            .then(left.line.cmp(&right.line))
            .then(left.callee.cmp(&right.callee))
    });
    calls.dedup();
}

pub(super) fn index_limits(index: &SymbolIndex) -> Vec<CoverageLimitEntry> {
    let mut limits = index
        .modules
        .iter()
        .filter_map(|(path, surface)| {
            let reason = match surface.coverage {
                ModuleCoverage::IndexedSurface => match surface.lexical_coverage {
                    LexicalCoverage::IndexedSubset => {
                        return (!surface.scope_limits.is_empty()).then(|| CoverageLimitEntry {
                            path: Some(path.to_string_lossy().into_owned()),
                            reason: SymbolCoverageLimit::UnsupportedScopeConstruct,
                        });
                    }
                    LexicalCoverage::Partial => SymbolCoverageLimit::UnsupportedScopeConstruct,
                    LexicalCoverage::Unavailable => {
                        SymbolCoverageLimit::CachedFactsContainNoLexicalIndex
                    }
                },
                ModuleCoverage::UnsupportedLanguage => SymbolCoverageLimit::ModuleParseUnavailable,
                ModuleCoverage::SourceBudgetExceeded
                | ModuleCoverage::ParseUnavailable
                | ModuleCoverage::FactsUnavailable
                | ModuleCoverage::SyntaxErrors => SymbolCoverageLimit::ModuleParseUnavailable,
            };
            Some(CoverageLimitEntry {
                path: Some(path.to_string_lossy().into_owned()),
                reason,
            })
        })
        .collect::<Vec<_>>();
    limits.extend(
        index
            .calls
            .iter()
            .filter(|call| {
                matches!(
                    call.resolution,
                    LocalResolution::Unresolved {
                        reason: LocalUnresolvedReason::UnsupportedCallShape
                    }
                )
            })
            .map(|call| CoverageLimitEntry {
                path: Some(call.module.to_string_lossy().into_owned()),
                reason: SymbolCoverageLimit::UnsupportedCallShape,
            }),
    );
    limits
}

pub(super) fn indexed_module_paths(before: &SymbolIndex, after: &SymbolIndex) -> BTreeSet<PathBuf> {
    before
        .modules
        .iter()
        .chain(after.modules.iter())
        .filter(|(_, surface)| surface.coverage == ModuleCoverage::IndexedSurface)
        .map(|(path, _)| path.clone())
        .collect()
}
