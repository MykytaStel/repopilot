use super::super::model::SemanticOperationKind;
use super::super::{MAX_CFG_NESTING, grammar, operations};
use super::{FunctionBuilder, SemanticOperation, SourceRange};
use tree_sitter::Node;

impl FunctionBuilder<'_> {
    pub(super) fn sequence(
        &mut self,
        container: Node<'_>,
        mut tails: Vec<u16>,
        depth: usize,
    ) -> Vec<u16> {
        for statement in grammar::statements(container) {
            tails = self.process_statement(statement, tails, depth);
        }
        tails
    }

    fn process_statement(
        &mut self,
        statement: Node<'_>,
        mut tails: Vec<u16>,
        depth: usize,
    ) -> Vec<u16> {
        if grammar::is_function(statement) {
            return tails;
        }
        if grammar::is_statement_container(statement) {
            return self.process_container(statement, tails, depth);
        }
        if let Some(branch) = grammar::branch(statement, self.language) {
            if depth >= MAX_CFG_NESTING {
                return self.skip_unsupported(
                    branch,
                    statement,
                    tails,
                    "control-flow nesting budget exceeded",
                );
            }
            return self.branch(branch, tails, depth + 1);
        }
        if grammar::unsupported_control(statement) {
            return self.skip_unsupported(
                statement,
                statement,
                tails,
                "control-flow construct is outside the pilot",
            );
        }
        self.append_statement(statement, &mut tails);
        tails
    }

    fn process_container(
        &mut self,
        container: Node<'_>,
        tails: Vec<u16>,
        depth: usize,
    ) -> Vec<u16> {
        if depth >= MAX_CFG_NESTING {
            return self.skip_unsupported(
                container,
                container,
                tails,
                "control-flow nesting budget exceeded",
            );
        }
        self.sequence(container, tails, depth + 1)
    }

    fn append_statement(&mut self, statement: Node<'_>, tails: &mut Vec<u16>) {
        let terminal = grammar::is_return(statement);
        let block = self.ensure_tail(tails, statement);
        self.extend_range(block, statement);
        self.append_operations(
            block,
            operations::collect(statement, self.content, self.language),
        );
        if let Some(return_node) = terminal {
            self.append(
                block,
                SemanticOperation {
                    kind: SemanticOperationKind::Return {
                        value: grammar::return_value(return_node)
                            .and_then(|value| grammar::text(value, self.content)),
                    },
                    range: SourceRange::from_node(return_node),
                },
            );
            tails.clear();
        }
    }

    fn skip_unsupported(
        &mut self,
        unsupported: Node<'_>,
        statement: Node<'_>,
        mut tails: Vec<u16>,
        reason: &str,
    ) -> Vec<u16> {
        self.record_unsupported(unsupported, reason);
        let block = self.ensure_tail(&mut tails, statement);
        self.extend_range(block, statement);
        tails
    }
}
