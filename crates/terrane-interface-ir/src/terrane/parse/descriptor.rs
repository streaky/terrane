use super::{Parser, TokenKind, declaration_name};
use crate::{Constructor, Field, FieldAccess, Owner};

impl Parser<'_> {
    pub(super) fn descriptor_member(
        &mut self,
        owner: &mut Owner,
        docs: &mut Option<String>,
    ) -> Result<bool, String> {
        let at = self.at();
        let next = self.tokens.get(self.pos + 1).map(|token| &token.kind);
        if self.text() == Some("function") && matches!(next, Some(TokenKind::Text("construct"))) {
            if owner.constructor.is_some() {
                return Err(at.error("duplicate constructor"));
            }
            let indent = self.token().indent;
            self.expect("function")?;
            self.expect("construct")?;
            let throws = if self.eat("throws") {
                Some(self.ty(0)?.node)
            } else {
                None
            };
            self.expect(";")?;
            let params = self.params()?;
            self.expect_end_line("constructor signature")?;
            let body = self.lexer.body(indent, true)?;
            self.next_line()?;
            owner.constructor = Some(Constructor {
                docs: docs.take(),
                params,
                throws,
                body,
            });
            return Ok(true);
        }
        let access = match self.text() {
            Some("function" | "async" | "mutable" | "consuming" | "unsafe") | None => {
                return Ok(false);
            }
            Some("static") if matches!(next, Some(TokenKind::Text("function" | "async"))) => {
                return Ok(false);
            }
            Some("static") => {
                self.pos += 1;
                FieldAccess::Static
            }
            Some("constant") => {
                self.pos += 1;
                FieldAccess::Constant
            }
            _ => FieldAccess::Instance,
        };
        let name = self.name(declaration_name, "a field name")?;
        if owner.fields.iter().any(|field| field.name == name) {
            return Err(at.error(format_args!("duplicate field `{name}`")));
        }
        let ty = self.ty(0)?.node;
        self.end_line("field type")?;
        owner.fields.push(Field {
            name: name.to_owned(),
            ty,
            access,
            docs: docs.take(),
        });
        Ok(true)
    }
}
