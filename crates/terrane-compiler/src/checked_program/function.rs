use super::CheckedBlock;
use crate::{
    semantics::{FunctionContract, SemanticUnit},
    syntax::{SyntaxKind, SyntaxNode},
};

#[derive(Clone, Copy)]
pub(crate) struct CheckedFunction<'a> {
    pub(crate) syntax: &'a SyntaxNode,
    pub(crate) contract: &'a FunctionContract,
    pub(crate) body: Option<CheckedBlock<'a>>,
    unit: &'a SemanticUnit,
}

impl<'a> CheckedFunction<'a> {
    pub(crate) fn new(syntax: &'a SyntaxNode, unit: &'a SemanticUnit) -> Self {
        let contract = unit
            .functions
            .iter()
            .find(|contract| contract.span == syntax.span)
            .expect("checked function has a declaration contract");
        Self::with_contract(syntax, contract, unit)
    }

    pub(crate) fn with_contract(
        syntax: &'a SyntaxNode,
        contract: &'a FunctionContract,
        unit: &'a SemanticUnit,
    ) -> Self {
        let body = syntax
            .children
            .iter()
            .find(|child| child.kind == SyntaxKind::Block)
            .map(|body| CheckedBlock::new(body, unit));
        Self {
            syntax,
            contract,
            body,
            unit,
        }
    }

    pub(crate) fn local_functions(self) -> Vec<Self> {
        fn collect<'a>(
            node: &'a SyntaxNode,
            unit: &'a SemanticUnit,
            functions: &mut Vec<CheckedFunction<'a>>,
        ) {
            match node.kind {
                SyntaxKind::FunctionDeclaration => {
                    functions.push(CheckedFunction::new(node, unit));
                }
                SyntaxKind::AnonymousFunction => {}
                _ => {
                    for child in &node.children {
                        collect(child, unit, functions);
                    }
                }
            }
        }

        let mut functions = Vec::new();
        if let Some(body) = self.body {
            collect(body.syntax(), self.unit, &mut functions);
        }
        functions
    }
}
