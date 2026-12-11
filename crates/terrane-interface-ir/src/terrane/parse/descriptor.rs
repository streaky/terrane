use super::{Parser, TokenKind};
use crate::terrane::{field_access, field_name};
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
        if self.at_method(self.pos) {
            return Ok(false);
        }
        let access = if let Some(access) = self.text().and_then(field_access) {
            self.pos += 1;
            access
        } else {
            FieldAccess::Instance
        };
        let name = self.name(|name| field_name(access, name).is_ok(), "a field name")?;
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
