//! AST definitions for Neverness to Everness (NTE) domain-specific language.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SourceLocation {
    pub line: usize,
    pub column: usize,
    pub offset: usize,
    /// Source range in UTF-16 code units, matching browser editor coordinates.
    pub length: usize,
}

impl fmt::Display for SourceLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.column)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Script {
    pub options: Vec<Field>,
    pub declarations: Vec<Declaration>,
    pub statements: Vec<Statement>,
}

pub enum ScriptItem<'a> {
    Declaration(&'a Declaration),
    Statement(&'a Statement),
}

impl ScriptItem<'_> {
    pub fn loc(&self) -> &SourceLocation {
        match self {
            Self::Declaration(value) => &value.loc,
            Self::Statement(value) => &value.loc,
        }
    }
}

impl Script {
    /// Recover authored order, including constants between configuration declarations.
    pub fn items(&self) -> Vec<ScriptItem<'_>> {
        let mut items: Vec<_> = self
            .declarations
            .iter()
            .map(ScriptItem::Declaration)
            .chain(self.statements.iter().map(ScriptItem::Statement))
            .collect();
        items.sort_by_key(|item| item.loc().offset);
        items
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub key: String,
    pub value: Expression,
    pub loc: SourceLocation,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AwakeningSelection {
    Rank(u32),
    Explicit(Vec<u32>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct LevelPair {
    pub loc: SourceLocation,
    pub current: u32,
    pub cap: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TalentLevels {
    Shared(Box<Expression>),
    Individual(Box<[Expression; 4]>),
}

impl TalentLevels {
    pub fn expressions(&self) -> &[Expression] {
        match self {
            Self::Shared(level) => std::slice::from_ref(level),
            Self::Individual(levels) => levels.as_slice(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DeclarationKind {
    Character {
        actor: String,
        level: Option<LevelPair>,
        awakening_loc: SourceLocation,
        awakening: Option<AwakeningSelection>,
        talents: Option<TalentLevels>,
        extra_fields: Vec<Field>,
    },
    Weapon {
        actor: String,
        weapon_id: String,
        id_loc: SourceLocation,
        refinement_loc: SourceLocation,
        refinement: Option<u32>,
        level: Option<LevelPair>,
        extra_fields: Vec<Field>,
    },
    Cartridge {
        actor: String,
        cartridge_id: String,
        id_loc: SourceLocation,
        count_loc: SourceLocation,
        count: u32,
    },
    Stats {
        actor: String,
        pairs: Vec<Field>,
    },
    PartyStats {
        pairs: Vec<Field>,
    },
    Target {
        pairs: Vec<Field>,
    },
    Active {
        actor: String,
        actor_loc: SourceLocation,
    },
    Hurt {
        pairs: Vec<Field>,
    },
    Incoming {
        actor: String,
        actor_loc: SourceLocation,
        pairs: Vec<Field>,
    },
    Dummy {
        kind_loc: SourceLocation,
        target_loc: SourceLocation,
        kind: String,
        target: Option<String>,
        pairs: Vec<Field>,
    },
    Interrupt {
        actor: String,
        actor_loc: SourceLocation,
        pairs: Vec<Field>,
    },
    Combat {
        actor: String,
        actor_loc: SourceLocation,
        pairs: Vec<Field>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Declaration {
    pub kind: DeclarationKind,
    pub loc: SourceLocation,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActionInvocation {
    pub action: String,
    pub params: Vec<Field>,
    pub count: Option<Expression>,
    pub loc: SourceLocation,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ForStatement {
    pub var_loc: SourceLocation,
    pub var_name: String,
    pub init: Expression,
    pub condition: Expression,
    pub update_loc: SourceLocation,
    pub update_var: String,
    pub update_expr: Expression,
    pub body: Vec<Statement>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RangeForStatement {
    pub var_loc: SourceLocation,
    pub var_name: String,
    pub start: Expression,
    pub end: Expression,
    pub inclusive: bool,
    pub body: Vec<Statement>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SetDestination {
    LacrimosaTechnique,
    MenacingGaze,
    CycleEnergy(String),
    TargetGauge(Expression),
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatementKind {
    Set {
        destination: SetDestination,
        value: Expression,
    },
    ActionList {
        actor: String,
        actions: Vec<ActionInvocation>,
    },
    Variable {
        name_loc: SourceLocation,
        name: String,
        is_const: bool,
        value: Expression,
    },
    Assignment {
        target: String,
        value: Expression,
    },
    If {
        condition: Expression,
        then_branch: Vec<Statement>,
        else_branch: Option<Vec<Statement>>,
    },
    Repeat {
        count: Expression,
        body: Vec<Statement>,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
    },
    For(Box<ForStatement>),
    RangeFor(Box<RangeForStatement>),
    Expression(Expression),
    Break,
    Continue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Statement {
    pub kind: StatementKind,
    pub loc: SourceLocation,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TimeUnit {
    Seconds,
    Milliseconds,
    Microseconds,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExpressionKind {
    Number {
        /// Exact authored decimal, without a time suffix. Never round via f64.
        decimal: String,
        unit: Option<TimeUnit>,
    },
    StringLiteral(String),
    Boolean(bool),
    Identifier(String),
    FieldAccess(Vec<String>),
    Unary {
        op: String,
        expr: Box<Expression>,
    },
    Binary {
        op: String,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    Call {
        callee: String,
        args: Vec<Expression>,
    },
    Range {
        min: Box<Expression>,
        max: Box<Expression>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Expression {
    /// Entire authored operand for type and domain checks. loc identifies the operator or name.
    pub range: SourceLocation,
    pub kind: ExpressionKind,
    pub loc: SourceLocation,
}
