//! A top-level `edit TARGET set key=value …` line (`spec/components-editing-sites` "Editing
//! model").

use crate::address::{AddressSegment, MemberAddress};
use crate::ast::{Edit, EditTarget};
use crate::error::ParseError;
use crate::lex::TokenKind;

use super::Parser;

/// The word that opens a top-level `edit` line.
pub const EDIT: &str = "edit";

/// The word that opens an edit's `key=value` list.
pub const SET: &str = "set";

/// The refusal for an `edit` line written in a body.
pub(super) const EDIT_IN_A_BODY: &str = "an `edit` line is a top-level line, not a line of a \
     body: it selects among the members of every `struct` and `def` body, so remove its indent and \
     write it among the items, before or after the bodies it changes";

impl Parser<'_> {
    /// The rest of an `edit` line, its keyword consumed from `start_byte`.
    pub(super) fn parse_edit(&mut self, start_byte: usize) -> Result<Edit, ParseError> {
        let target = self.parse_edit_target()?;
        if !self.match_keyword(SET) {
            return Err(ParseError::Syntax {
                position: self.position(),
                message: format!(
                    "expected `set` after the edit's selector or address, then the keys it sets: \
                     `edit {} set key=value`",
                    &self.source[target.span().clone()],
                ),
            });
        }
        let mut set = Vec::new();
        while !self.peek_is(&TokenKind::Newline) && !self.at_eof() {
            set.push(self.parse_arg()?);
        }
        if set.is_empty() {
            return Err(ParseError::Syntax {
                position: self.position(),
                message: "an edit sets at least one `key=value` after `set`".into(),
            });
        }
        let span = start_byte..self.last_byte();
        self.expect_newline()?;
        Ok(Edit { target, set, span })
    }

    /// A selector, `KEYWORD[attr=value]…`, or an address, `ROLE@SIDE[N]` steps joined by `.`.
    fn parse_edit_target(&mut self) -> Result<EditTarget, ParseError> {
        let start = self.current_byte();
        let (keyword, keyword_span) = self.expect_ident_spanned()?;
        let opens_attrs = self.peek_is(&TokenKind::LBracket)
            && !matches!(
                self.tokens.get(self.pos + 1).map(|t| &t.kind),
                Some(TokenKind::Int { .. })
            );
        if opens_attrs {
            let attrs = self.parse_selector_brackets()?;
            return Ok(EditTarget::Selector {
                keyword,
                attrs,
                keyword_span,
                span: start..self.last_byte(),
            });
        }
        if !self.peek_is(&TokenKind::At) && !self.peek_is(&TokenKind::LBracket) {
            return Err(ParseError::Syntax {
                position: self.position(),
                message: format!(
                    "expected `[` or `@` after `{keyword}`: an edit selects by a selector, \
                     `{keyword}[class=NAME]`, or by an address, `{keyword}@front[0]` for a member \
                     on a wall or `{keyword}[0]` for one on none"
                ),
            });
        }
        let mut address = MemberAddress::new(self.parse_address_step(keyword)?);
        let mut keyword_spans = vec![keyword_span];
        while self.peek_is(&TokenKind::Dot) {
            self.advance();
            let (role, span) = self.expect_ident_spanned()?;
            keyword_spans.push(span);
            address = address.child(self.parse_address_step(role)?);
        }
        Ok(EditTarget::Address {
            address,
            keyword_spans,
            span: start..self.last_byte(),
        })
    }

    /// One address step of `role`, after its keyword: `@front[0]`, or `[1]` on no wall.
    fn parse_address_step(&mut self, role: String) -> Result<AddressSegment, ParseError> {
        let side = if self.peek_is(&TokenKind::At) {
            self.advance();
            Some(self.parse_address_side()?)
        } else {
            None
        };
        let index = self.parse_address_index(&role)?;
        Ok(AddressSegment::new(role, side, index))
    }

    /// The wall after an address step's `@`: `front`, or a dotted one such as `inside.back`.
    fn parse_address_side(&mut self) -> Result<String, ParseError> {
        let mut side = self.expect_ident()?;
        while self.peek_is(&TokenKind::Dot) {
            self.advance();
            side.push('.');
            side.push_str(&self.expect_ident()?);
        }
        Ok(side)
    }

    /// The `[N]` that ends an address step of `role`.
    fn parse_address_index(&mut self, role: &str) -> Result<u32, ParseError> {
        let position = self.position();
        let shape = || ParseError::Syntax {
            position,
            message: format!(
                "an address step ends in its count among the `{role}` members on its wall, a \
                 whole number in brackets: `{role}[0]`"
            ),
        };
        if !self.peek_is(&TokenKind::LBracket) {
            return Err(shape());
        }
        self.advance();
        let at_count = self.position();
        let Some(TokenKind::Int { lexeme }) = self.peek().map(|t| &t.kind) else {
            return Err(shape());
        };
        let index = lexeme.parse::<u32>().map_err(|_| ParseError::Syntax {
            position: at_count,
            message: format!(
                "`{role}[{lexeme}]` counts past {max}, the most an address step counts",
                max = u32::MAX,
            ),
        })?;
        self.advance();
        self.expect(&TokenKind::RBracket)?;
        Ok(index)
    }
}
