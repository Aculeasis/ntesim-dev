use super::cursor::Parser;
use super::error::ParserError;
use crate::dsl::ast::*;
use crate::dsl::lexer::{Token, TokenKind};
use std::collections::BTreeSet;

impl Parser {
    pub fn parse_script(&mut self) -> Result<Script, ParserError> {
        let options = if let TokenKind::Ident(name) = self.peek() {
            if name == "options"
                && !self
                    .tokens
                    .get(self.pos + 1)
                    .is_some_and(|t| t.kind == TokenKind::Eq)
            {
                self.parse_options()?
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        let mut declarations = Vec::new();
        let mut statements = Vec::new();
        let mut rotation_started = false;

        while self.peek() != &TokenKind::Eof {
            if self.is_declaration_start() {
                if rotation_started {
                    return Err(ParserError {
                        message: "configuration must precede rotation statements".to_string(),
                        loc: self.current_loc(),
                    });
                }
                declarations.push(self.parse_declaration()?);
            } else {
                let statement = self.parse_statement()?;
                if !matches!(
                    statement.kind,
                    StatementKind::Variable { is_const: true, .. }
                        | StatementKind::Set {
                            destination: SetDestination::LacrimosaTechnique,
                            ..
                        }
                ) {
                    rotation_started = true;
                }
                statements.push(statement);
            }
        }

        Ok(Script {
            options,
            declarations,
            statements,
        })
    }

    fn is_declaration_start(&self) -> bool {
        match self.peek() {
            TokenKind::Ident(name) => {
                if self
                    .tokens
                    .get(self.pos + 1)
                    .is_some_and(|t| t.kind == TokenKind::Eq)
                    || matches!(
                        name.as_str(),
                        "let" | "const" | "if" | "while" | "repeat" | "for" | "set"
                    )
                {
                    return false;
                }
                if name == "active"
                    || name == "hurt"
                    || name == "incoming"
                    || name == "options"
                    || name == "dummy"
                    || name == "interrupt"
                    || name == "combat"
                {
                    return true;
                }
                if let Some(Token {
                    kind: TokenKind::Ident(next),
                    ..
                }) = self.tokens.get(self.pos + 1)
                {
                    return name == "target" || next == "char" || next == "add";
                }
                false
            }
            _ => false,
        }
    }

    fn parse_options(&mut self) -> Result<Vec<Field>, ParserError> {
        self.advance();
        self.parse_declaration_pairs()
    }

    fn parse_declaration(&mut self) -> Result<Declaration, ParserError> {
        let loc = self.current_loc();
        let name = self.expect_ident()?;
        match name.as_str() {
            "options" => Err(ParserError {
                message: "Declare options only once, at the beginning of the script.".into(),
                loc,
            }),
            "target" => self.parse_target_decl(loc),
            "active" => self.parse_active_decl(loc),
            "hurt" => self.parse_hurt_decl(loc),
            "incoming" => self.parse_incoming_decl(loc),
            "dummy" => self.parse_dummy_decl(loc),
            "interrupt" => self.parse_interrupt_decl(loc),
            "combat" => self.parse_combat_decl(loc),
            "party" => {
                self.expect(&TokenKind::Ident("add".into()))?;
                self.expect(&TokenKind::Ident("stats".into()))?;
                Ok(Declaration {
                    kind: DeclarationKind::PartyStats {
                        pairs: self.parse_declaration_pairs()?,
                    },
                    loc,
                })
            }
            actor => {
                let keyword_loc = self.current_loc();
                let second = self.expect_ident()?;
                if second == "char" {
                    self.parse_character_decl(actor.to_string(), loc)
                } else if second == "add" {
                    self.parse_add_decl(actor.to_string(), loc)
                } else {
                    Err(ParserError {
                        message: format!(
                            "unexpected declaration keyword '{second}' after '{actor}'"
                        ),
                        loc: keyword_loc,
                    })
                }
            }
        }
    }

    fn parse_character_decl(
        &mut self,
        actor: String,
        loc: SourceLocation,
    ) -> Result<Declaration, ParserError> {
        let mut level = None;
        let mut awakening = None;
        let mut awakening_loc = loc.clone();
        let mut talents = None;
        let mut extra_fields = Vec::new();
        let mut keys = BTreeSet::new();

        while self.peek() != &TokenKind::Semicolon && self.peek() != &TokenKind::Eof {
            if self.match_token(&TokenKind::Plus) {
                // +params=[...]
                let p_loc = self.current_loc();
                let p = self.expect_ident()?;
                if p != "params" {
                    return Err(ParserError {
                        message: format!("expected 'params' after '+', got '{p}'"),
                        loc: p_loc,
                    });
                }
                self.expect(&TokenKind::Eq)?;
                self.expect(&TokenKind::LBracket)?;
                while self.peek() != &TokenKind::RBracket && self.peek() != &TokenKind::Eof {
                    extra_fields.push(self.field(&mut keys)?);
                    if !self.match_token(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RBracket)?;
                continue;
            }

            let (key, key_loc) = self.unique_key(&mut keys)?;
            self.expect(&TokenKind::Eq)?;
            match key.as_str() {
                "lvl" => {
                    level = Some(self.parse_level()?);
                }
                "awakening" => {
                    let start = self.current_loc();
                    awakening = Some(self.parse_awakening()?);
                    awakening_loc = self.consumed_range(start);
                }
                "talent" => {
                    talents = Some(self.parse_talents()?);
                }
                _ => {
                    let val = self.parse_expression()?;
                    extra_fields.push(Field {
                        key,
                        loc: key_loc,
                        value: val,
                    });
                }
            }
        }
        self.expect(&TokenKind::Semicolon)?;
        Ok(Declaration {
            kind: DeclarationKind::Character {
                actor,
                level,
                awakening,
                awakening_loc,
                talents,
                extra_fields,
            },
            loc,
        })
    }

    fn parse_level(&mut self) -> Result<LevelPair, ParserError> {
        let start = self.current_loc();
        let current = self.expect_integer()?;
        self.expect(&TokenKind::Slash)?;
        let cap = self.expect_integer()?;
        Ok(LevelPair {
            current,
            cap,
            loc: self.consumed_range(start),
        })
    }

    fn parse_awakening(&mut self) -> Result<AwakeningSelection, ParserError> {
        if self.match_token(&TokenKind::LBracket) {
            let mut items = Vec::new();
            while self.peek() != &TokenKind::RBracket && self.peek() != &TokenKind::Eof {
                items.push(self.expect_integer()?);
                if !self.match_token(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RBracket)?;
            Ok(AwakeningSelection::Explicit(items))
        } else {
            Ok(AwakeningSelection::Rank(self.expect_integer()?))
        }
    }

    fn parse_talents(&mut self) -> Result<TalentLevels, ParserError> {
        let normal = self.parse_expression()?;
        if self.peek() != &TokenKind::Comma {
            return Ok(TalentLevels::Shared(Box::new(normal)));
        }
        let invalid_count = |loc| ParserError {
            message: "talent requires one level or four levels (Normal, Skill, Ultimate, QTE)."
                .into(),
            loc,
        };
        let mut next = || {
            if !self.match_token(&TokenKind::Comma) {
                return Err(invalid_count(self.current_loc()));
            }
            self.parse_expression()
        };
        let levels = [normal, next()?, next()?, next()?];
        if self.peek() == &TokenKind::Comma {
            return Err(invalid_count(self.current_loc()));
        }
        Ok(TalentLevels::Individual(Box::new(levels)))
    }

    fn parse_add_decl(
        &mut self,
        actor: String,
        loc: SourceLocation,
    ) -> Result<Declaration, ParserError> {
        let add_type_loc = self.current_loc();
        let add_type = self.expect_ident()?;
        match add_type.as_str() {
            "weapon" => {
                self.expect(&TokenKind::Eq)?;
                let id_loc = self.current_loc();
                let weapon_id = self.expect_ident()?;
                let mut refinement = None;
                let mut refinement_loc = loc.clone();
                let mut level = None;
                let mut extra_fields = Vec::new();
                let mut keys = BTreeSet::from(["weapon".to_string()]);
                while self.peek() != &TokenKind::Semicolon && self.peek() != &TokenKind::Eof {
                    let (k, key_loc) = self.unique_key(&mut keys)?;
                    self.expect(&TokenKind::Eq)?;
                    if k == "refine" {
                        refinement_loc = self.current_loc();
                        refinement = Some(self.expect_integer()?);
                    } else if k == "lvl" {
                        level = Some(self.parse_level()?);
                    } else {
                        extra_fields.push(Field {
                            key: k,
                            loc: key_loc,
                            value: self.parse_expression()?,
                        });
                    }
                }
                self.expect(&TokenKind::Semicolon)?;
                Ok(Declaration {
                    kind: DeclarationKind::Weapon {
                        actor,
                        weapon_id,
                        id_loc,
                        refinement,
                        refinement_loc,
                        level,
                        extra_fields,
                    },
                    loc,
                })
            }
            "cartridge" => {
                self.expect(&TokenKind::Eq)?;
                let id_loc = self.current_loc();
                let cartridge_id = self.expect_ident()?;
                let count_key_loc = self.current_loc();
                let count_key = self.expect_ident()?;
                if count_key != "count" {
                    return Err(ParserError {
                        message: format!(
                            "expected 'count' in cartridge declaration, got '{count_key}'"
                        ),
                        loc: count_key_loc,
                    });
                }
                self.expect(&TokenKind::Eq)?;
                let count_loc = self.current_loc();
                let count = self.expect_integer()?;
                self.expect(&TokenKind::Semicolon)?;
                Ok(Declaration {
                    kind: DeclarationKind::Cartridge {
                        actor,
                        cartridge_id,
                        id_loc,
                        count,
                        count_loc,
                    },
                    loc,
                })
            }
            "stats" => {
                let pairs = self.parse_declaration_pairs()?;
                Ok(Declaration {
                    kind: DeclarationKind::Stats { actor, pairs },
                    loc,
                })
            }
            other => Err(ParserError {
                message: format!("unknown add type '{other}'"),
                loc: add_type_loc,
            }),
        }
    }

    fn parse_declaration_pairs(&mut self) -> Result<Vec<Field>, ParserError> {
        let mut pairs = Vec::new();
        let mut keys = BTreeSet::new();
        while self.peek() != &TokenKind::Semicolon && self.peek() != &TokenKind::Eof {
            pairs.push(self.field(&mut keys)?);
        }
        self.expect(&TokenKind::Semicolon)?;
        Ok(pairs)
    }

    fn parse_target_decl(&mut self, loc: SourceLocation) -> Result<Declaration, ParserError> {
        let pairs = self.parse_declaration_pairs()?;
        Ok(Declaration {
            kind: DeclarationKind::Target { pairs },
            loc,
        })
    }

    fn parse_active_decl(&mut self, loc: SourceLocation) -> Result<Declaration, ParserError> {
        let actor_loc = self.current_loc();
        let actor = self.expect_ident()?;
        self.expect(&TokenKind::Semicolon)?;
        Ok(Declaration {
            kind: DeclarationKind::Active { actor, actor_loc },
            loc,
        })
    }

    fn parse_hurt_decl(&mut self, loc: SourceLocation) -> Result<Declaration, ParserError> {
        let every_loc = self.current_loc();
        let every = self.expect_ident()?;
        if every != "every" {
            return Err(ParserError {
                message: format!("expected 'every' after 'hurt', got '{every}'"),
                loc: every_loc,
            });
        }
        let mut pairs = Vec::new();
        let mut keys = BTreeSet::new();
        while self.peek() != &TokenKind::Semicolon && self.peek() != &TokenKind::Eof {
            let (k, key_loc) = self.unique_key(&mut keys)?;
            self.expect(&TokenKind::Eq)?;
            let first = self.parse_expression()?;
            let expr = if self.peek() == &TokenKind::Comma {
                self.advance();
                let second = self.parse_expression()?;
                Expression {
                    loc: first.loc.clone(),
                    range: self.consumed_range(first.range.clone()),
                    kind: ExpressionKind::Range {
                        min: Box::new(first),
                        max: Box::new(second),
                    },
                }
            } else {
                first
            };
            pairs.push(Field {
                key: k,
                loc: key_loc,
                value: expr,
            });
        }
        self.expect(&TokenKind::Semicolon)?;
        Ok(Declaration {
            kind: DeclarationKind::Hurt { pairs },
            loc,
        })
    }

    fn parse_dummy_decl(&mut self, loc: SourceLocation) -> Result<Declaration, ParserError> {
        let target_loc = self.current_loc();
        let first = self.expect_ident()?;
        let (target, kind_loc, kind) = if first.starts_with('t')
            && first.len() > 1
            && first[1..].chars().all(|c| c.is_ascii_digit())
        {
            (Some(first), self.current_loc(), self.expect_ident()?)
        } else {
            (None, target_loc.clone(), first)
        };
        let pairs = self.parse_declaration_pairs()?;
        Ok(Declaration {
            kind: DeclarationKind::Dummy {
                kind,
                kind_loc,
                target_loc,
                target,
                pairs,
            },
            loc,
        })
    }

    fn parse_interrupt_decl(&mut self, loc: SourceLocation) -> Result<Declaration, ParserError> {
        let actor_loc = self.current_loc();
        let actor = self.expect_ident()?;
        let pairs = self.parse_declaration_pairs()?;
        Ok(Declaration {
            kind: DeclarationKind::Interrupt {
                actor,
                actor_loc,
                pairs,
            },
            loc,
        })
    }

    fn parse_combat_decl(&mut self, loc: SourceLocation) -> Result<Declaration, ParserError> {
        let actor_loc = self.current_loc();
        let actor = self.expect_ident()?;
        let pairs = self.parse_declaration_pairs()?;
        Ok(Declaration {
            kind: DeclarationKind::Combat {
                actor,
                actor_loc,
                pairs,
            },
            loc,
        })
    }

    fn parse_incoming_decl(&mut self, loc: SourceLocation) -> Result<Declaration, ParserError> {
        let actor_loc = self.current_loc();
        let actor = self.expect_ident()?;
        let pairs = self.parse_declaration_pairs()?;
        Ok(Declaration {
            kind: DeclarationKind::Incoming {
                actor,
                actor_loc,
                pairs,
            },
            loc,
        })
    }
}
