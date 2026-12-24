use super::cursor::Parser;
use super::error::ParserError;
use crate::dsl::ast::*;
use crate::dsl::lexer::TokenKind;
use std::collections::BTreeSet;

impl Parser {
    pub fn parse_statement(&mut self) -> Result<Statement, ParserError> {
        let loc = self.current_loc();
        match self.peek() {
            TokenKind::Ident(name) => {
                let name = name.clone();
                if self
                    .tokens
                    .get(self.pos + 1)
                    .is_some_and(|t| t.kind == TokenKind::Eq)
                {
                    self.advance();
                    self.advance(); // consume '='
                    let value = self.parse_expression()?;
                    self.expect(&TokenKind::Semicolon)?;
                    return Ok(Statement {
                        kind: StatementKind::Assignment {
                            target: name,
                            value,
                        },
                        loc,
                    });
                }
                match name.as_str() {
                    "set"
                        if self
                            .tokens
                            .get(self.pos + 1)
                            .is_some_and(|token| matches!(token.kind, TokenKind::Ident(_))) =>
                    {
                        self.advance();
                        self.parse_set(loc)
                    }
                    "let" => {
                        self.advance();
                        self.parse_let_or_const(false, loc)
                    }
                    "const" => {
                        self.advance();
                        self.parse_let_or_const(true, loc)
                    }
                    "if" => {
                        self.advance();
                        self.parse_if(loc)
                    }
                    "repeat" => {
                        self.advance();
                        self.parse_repeat(loc)
                    }
                    "while" => {
                        self.advance();
                        self.parse_while(loc)
                    }
                    "for" => {
                        self.advance();
                        self.parse_for(loc)
                    }
                    "break" => {
                        self.advance();
                        self.expect(&TokenKind::Semicolon)?;
                        Ok(Statement {
                            kind: StatementKind::Break,
                            loc,
                        })
                    }
                    "continue" => {
                        self.advance();
                        self.expect(&TokenKind::Semicolon)?;
                        Ok(Statement {
                            kind: StatementKind::Continue,
                            loc,
                        })
                    }
                    _ => {
                        if self
                            .tokens
                            .get(self.pos + 1)
                            .is_some_and(|t| matches!(t.kind, TokenKind::Ident(_)))
                        {
                            self.advance();
                            return self.parse_action_list(name, loc);
                        }
                        let expr = self.parse_expression()?;
                        self.expect(&TokenKind::Semicolon)?;
                        Ok(Statement {
                            kind: StatementKind::Expression(expr),
                            loc,
                        })
                    }
                }
            }
            _ => {
                let expr = self.parse_expression()?;
                self.expect(&TokenKind::Semicolon)?;
                Ok(Statement {
                    kind: StatementKind::Expression(expr),
                    loc,
                })
            }
        }
    }

    fn parse_set(&mut self, loc: SourceLocation) -> Result<Statement, ParserError> {
        let owner_loc = self.current_loc();
        let owner = self.expect_ident()?;
        self.expect(&TokenKind::Dot)?;
        let group_loc = self.current_loc();
        let group = self.expect_ident()?;
        self.expect(&TokenKind::Dot)?;
        let field = self.expect_ident()?;
        let destination = match (owner.as_str(), group.as_str(), field.as_str()) {
            ("target", _, "break_gauge") => SetDestination::TargetGauge(Expression {
                kind: ExpressionKind::Identifier(group),
                range: group_loc.clone(),
                loc: group_loc,
            }),
            ("shinku", "res", "menacing_gaze") => SetDestination::MenacingGaze,
            ("lacrimosa", "params", "technique") => SetDestination::LacrimosaTechnique,
            (actor, "res", "cycle") if actor != "target" => SetDestination::CycleEnergy(owner),
            _ => {
                return Err(ParserError {
                    message: format!("Field '{owner}.{group}.{field}' cannot be set."),
                    loc: self.consumed_range(owner_loc),
                });
            }
        };
        self.expect(&TokenKind::Eq)?;
        let value = self.parse_expression()?;
        self.expect(&TokenKind::Semicolon)?;
        Ok(Statement {
            kind: StatementKind::Set { destination, value },
            loc,
        })
    }

    fn parse_action_list(
        &mut self,
        actor: String,
        loc: SourceLocation,
    ) -> Result<Statement, ParserError> {
        let mut actions = Vec::new();
        loop {
            let act_loc = self.current_loc();
            let action = self.expect_ident()?;
            let mut params = Vec::new();
            let mut keys = BTreeSet::new();
            if self.match_token(&TokenKind::LBracket) {
                while self.peek() != &TokenKind::RBracket && self.peek() != &TokenKind::Eof {
                    params.push(self.field(&mut keys)?);
                    if !self.match_token(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RBracket)?;
            }
            let count = if self.match_token(&TokenKind::Colon) {
                let loc = self.current_loc();
                let count = self.expect_integer()?;
                if count == 0 {
                    return Err(ParserError {
                        message: "action repeat count must be positive".to_string(),
                        loc,
                    });
                }
                Some(Expression {
                    range: loc.clone(),
                    kind: ExpressionKind::Number {
                        decimal: count.to_string(),
                        unit: None,
                    },
                    loc,
                })
            } else {
                None
            };
            actions.push(ActionInvocation {
                action,
                params,
                count,
                loc: act_loc,
            });
            if !self.match_token(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::Semicolon)?;
        Ok(Statement {
            kind: StatementKind::ActionList { actor, actions },
            loc,
        })
    }

    fn parse_let_or_const(
        &mut self,
        is_const: bool,
        loc: SourceLocation,
    ) -> Result<Statement, ParserError> {
        let name_loc = self.current_loc();
        let name = self.expect_ident()?;
        self.expect(&TokenKind::Eq)?;
        let value = self.parse_expression()?;
        self.expect(&TokenKind::Semicolon)?;
        Ok(Statement {
            kind: StatementKind::Variable {
                name_loc,
                name,
                is_const,
                value,
            },
            loc,
        })
    }

    fn parse_block(&mut self) -> Result<Vec<Statement>, ParserError> {
        self.nested(Self::parse_block_inner)
    }

    fn parse_block_inner(&mut self) -> Result<Vec<Statement>, ParserError> {
        self.expect(&TokenKind::LBrace)?;
        let mut statements = Vec::new();
        while self.peek() != &TokenKind::RBrace && self.peek() != &TokenKind::Eof {
            statements.push(self.parse_statement()?);
        }
        self.expect(&TokenKind::RBrace)?;
        Ok(statements)
    }

    fn parse_if(&mut self, loc: SourceLocation) -> Result<Statement, ParserError> {
        self.nested(|parser| parser.parse_if_inner(loc))
    }

    fn parse_if_inner(&mut self, loc: SourceLocation) -> Result<Statement, ParserError> {
        let condition = self.parse_expression()?;
        let then_branch = self.parse_block()?;
        let else_branch = if let TokenKind::Ident(name) = self.peek() {
            if name == "else" {
                self.advance();
                if let TokenKind::Ident(next) = self.peek() {
                    if next == "if" {
                        let if_loc = self.current_loc();
                        self.advance();
                        Some(vec![self.parse_if(if_loc)?])
                    } else {
                        Some(self.parse_block()?)
                    }
                } else {
                    Some(self.parse_block()?)
                }
            } else {
                None
            }
        } else {
            None
        };
        Ok(Statement {
            kind: StatementKind::If {
                condition,
                then_branch,
                else_branch,
            },
            loc,
        })
    }

    fn parse_repeat(&mut self, loc: SourceLocation) -> Result<Statement, ParserError> {
        let count = self.parse_expression()?;
        let body = self.parse_block()?;
        Ok(Statement {
            kind: StatementKind::Repeat { count, body },
            loc,
        })
    }

    fn parse_while(&mut self, loc: SourceLocation) -> Result<Statement, ParserError> {
        let condition = self.parse_expression()?;
        let body = self.parse_block()?;
        Ok(Statement {
            kind: StatementKind::While { condition, body },
            loc,
        })
    }

    fn parse_for(&mut self, loc: SourceLocation) -> Result<Statement, ParserError> {
        let name_loc = self.current_loc();
        let name = self.expect_ident()?;
        if name == "let" {
            let var_loc = self.current_loc();
            let var_name = self.expect_ident()?;
            if var_name != "in" || self.check(&TokenKind::Eq) {
                return self.parse_classic_for(var_name, var_loc, loc);
            }
        } else {
            self.expect(&TokenKind::Ident("in".into()))?;
        }
        let start = self.parse_expression()?;
        let inclusive = self.match_token(&TokenKind::DotDotEq);
        if !inclusive {
            self.expect(&TokenKind::DotDot)?;
        }
        let end = self.parse_expression()?;
        let body = self.parse_block()?;
        Ok(Statement {
            kind: StatementKind::RangeFor(Box::new(RangeForStatement {
                var_name: name,
                var_loc: name_loc,
                start,
                end,
                inclusive,
                body,
            })),
            loc,
        })
    }

    fn parse_classic_for(
        &mut self,
        var_name: String,
        var_loc: SourceLocation,
        loc: SourceLocation,
    ) -> Result<Statement, ParserError> {
        self.expect(&TokenKind::Eq)?;
        let init = self.parse_expression()?;
        self.expect(&TokenKind::Semicolon)?;
        let condition = self.parse_expression()?;
        self.expect(&TokenKind::Semicolon)?;
        let update_loc = self.current_loc();
        let update_var = self.expect_ident()?;
        self.expect(&TokenKind::Eq)?;
        let update_expr = self.parse_expression()?;
        let body = self.parse_block()?;
        Ok(Statement {
            kind: StatementKind::For(Box::new(ForStatement {
                var_name,
                init,
                condition,
                update_var,
                update_loc,
                var_loc,
                update_expr,
                body,
            })),
            loc,
        })
    }
}
