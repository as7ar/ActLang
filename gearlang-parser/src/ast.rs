use gearlang_core::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub statements: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    pub kind: StatementKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StatementKind {
    VariableDeclaration {
        name: String,
        ty: Option<TypeName>,
        initializer: Option<Expression>,
        is_const: bool,
    },
    Expression(Expression),
    If {
        condition: Expression,
        then_branch: Box<Statement>,
        else_branch: Option<Box<Statement>>,
    },
    Block(Vec<Statement>),
    Import {
        path: Vec<String>,
        alias: Option<String>,
    },
    Define {
        url: String,
        alias: String,
    },
    Match {
        value: Expression,
        arms: Vec<MatchArm>,
    },
    While {
        condition: Expression,
        body: Box<Statement>,
    },
    For {
        name: String,
        iterable: Expression,
        body: Box<Statement>,
    },
    Break,
    Continue,
    Function {
        name: String,
        parameters: Vec<FunctionParameter>,
        return_type: Option<TypeName>,
        body: Box<Statement>,
    },
    Struct {
        name: String,
        fields: Vec<StructField>,
    },
    Return(Option<Expression>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructField {
    pub name: String,
    pub ty: TypeName,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionParameter {
    pub name: String,
    pub ty: Option<TypeName>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub pattern: Option<Expression>,
    pub body: Statement,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expression {
    pub kind: ExpressionKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExpressionKind {
    Literal(Literal),
    Identifier(String),

    Unary {
        operator: UnaryOperator,
        operand: Box<Expression>,
    },

    Binary {
        left: Box<Expression>,
        operator: BinaryOperator,
        right: Box<Expression>,
    },

    Assignment {
        name: String,
        value: Box<Expression>,
    },
    MemberAssignment {
        object: Box<Expression>,
        name: String,
        value: Box<Expression>,
    },
    IndexAssignment {
        object: Box<Expression>,
        index: Box<Expression>,
        value: Box<Expression>,
    },

    Call {
        callee: Vec<String>,
        arguments: Vec<Expression>,
    },
    Member {
        object: Box<Expression>,
        name: String,
    },
    StructLiteral {
        name: String,
        fields: Vec<(String, Expression)>,
    },
    Array(Vec<Expression>),
    Index {
        object: Box<Expression>,
        index: Box<Expression>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Integer(i64),
    Float(f64),
    Boolean(bool),
    String(String),
    Character(char),
    Null,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeName {
    Int,
    Float,
    Bool,
    String,
    Char,
    Custom(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOperator {
    Negate,
    Not,
    BitNot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOperator {
    Assign,
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,

    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,

    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    ShiftLeft,
    ShiftRight,
}
