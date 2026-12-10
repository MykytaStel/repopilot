use super::super::model::{
    DirectCallSite, LexicalReference, LocalAmbiguityReason, LocalResolution, LocalUnresolvedReason,
};
use super::model::LexicalModule;

pub(super) fn resolve(module: &mut LexicalModule) {
    for raw in &module.raw_references {
        let resolution = if raw.unsupported_call_shape {
            LocalResolution::Unresolved {
                reason: LocalUnresolvedReason::UnsupportedCallShape,
            }
        } else {
            resolve_name(module, raw.scope_index, &raw.name)
        };
        let scope = &module.scopes[raw.scope_index];
        module.references.push(LexicalReference {
            module: module.module.clone(),
            name: raw.name.clone(),
            kind: raw.kind,
            scope_id: scope.id.clone(),
            line: raw.line,
            byte_start: raw.byte_start,
            byte_end: raw.byte_end,
            resolution: resolution.clone(),
        });
        if raw.kind == super::super::model::ReferenceKind::Call {
            module.calls.push(DirectCallSite {
                module: module.module.clone(),
                callee: raw.name.clone(),
                scope_id: scope.id.clone(),
                caller_symbol: scope.function_owner.clone(),
                line: raw.line,
                byte_start: raw.byte_start,
                byte_end: raw.byte_end,
                is_test_file: raw.is_test_file,
                resolution,
            });
        }
    }
    module.references.sort_by(|left, right| {
        left.line
            .cmp(&right.line)
            .then(left.byte_start.cmp(&right.byte_start))
            .then(left.name.cmp(&right.name))
    });
    module.calls.sort_by(|left, right| {
        left.line
            .cmp(&right.line)
            .then(left.byte_start.cmp(&right.byte_start))
            .then(left.callee.cmp(&right.callee))
    });
}

fn resolve_name(module: &LexicalModule, mut scope: usize, name: &str) -> LocalResolution {
    loop {
        if let Some(bindings) = module.scopes[scope].bindings.get(name) {
            let candidates = bindings
                .iter()
                .filter_map(|index| module.declarations.get(*index))
                .map(|declaration| declaration.id.clone())
                .collect::<Vec<_>>();
            return match candidates.as_slice() {
                [declaration_id] => LocalResolution::Unique {
                    declaration_id: declaration_id.clone(),
                },
                _ => LocalResolution::Ambiguous {
                    candidates,
                    reason: LocalAmbiguityReason::DuplicateBindingsInScope,
                },
            };
        }
        let Some(parent) = module.scopes[scope].parent else {
            return LocalResolution::Unresolved {
                reason: LocalUnresolvedReason::NoBindingInScope,
            };
        };
        scope = parent;
    }
}
