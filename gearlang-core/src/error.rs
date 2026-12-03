use crate::span::Span;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorPhase {
    Lexer,
    Parser,
    Runtime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub phase: ErrorPhase,
    pub message: String,
    pub span: Option<Span>,
}

impl Diagnostic {
    pub fn new(phase: ErrorPhase, message: impl Into<String>, span: Option<Span>) -> Self {
        Self {
            phase,
            message: message.into(),
            span,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearError {
    pub diagnostic: Diagnostic,
}

impl GearError {
    pub fn new(diagnostic: Diagnostic) -> Self {
        Self { diagnostic }
    }
}

impl Display for GearError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:?} Error: {}",
            self.diagnostic.phase, self.diagnostic.message
        )
    }
}

impl std::error::Error for GearError {}

pub type Result<T> = std::result::Result<T, GearError>;
