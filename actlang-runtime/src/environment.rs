use std::{cell::RefCell, collections::HashMap, rc::Rc};

use crate::Value;
use actlang_parser::TypeName;

pub type EnvironmentRef = Rc<RefCell<Environment>>;

#[derive(Debug, Clone)]
struct Variable {
    value: Value,
    is_const: bool,
    ty: Option<TypeName>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvironmentError {
    UndefinedVariable(String),
    ConstantAssignment(String),
    AlreadyDeclared(String),
    TypeMismatch(String),
}

pub struct Environment {
    variables: HashMap<String, Variable>,
    parent: Option<EnvironmentRef>,
}

impl Environment {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
            parent: None,
        }
    }

    pub fn with_parent(parent: EnvironmentRef) -> Self {
        Self {
            variables: HashMap::new(),
            parent: Some(parent),
        }
    }

    pub fn shared() -> EnvironmentRef {
        Rc::new(RefCell::new(Self::new()))
    }

    pub fn define(
        &mut self,
        name: impl Into<String>,
        value: Value,
        is_const: bool,
    ) -> Result<(), EnvironmentError> {
        self.define_typed(name, value, is_const, None)
    }

    pub fn define_typed(
        &mut self,
        name: impl Into<String>,
        value: Value,
        is_const: bool,
        ty: Option<TypeName>,
    ) -> Result<(), EnvironmentError> {
        let name = name.into();

        if self.variables.contains_key(&name) {
            return Err(EnvironmentError::AlreadyDeclared(name));
        }

        if ty
            .as_ref()
            .is_some_and(|ty| !Self::matches_type(ty, &value))
        {
            return Err(EnvironmentError::TypeMismatch(name));
        }

        self.variables.insert(
            name,
            Variable {
                value,
                is_const,
                ty,
            },
        );
        Ok(())
    }

    pub fn get(&self, name: &str) -> Result<Value, EnvironmentError> {
        if let Some(variable) = self.variables.get(name) {
            return Ok(variable.value.clone());
        }

        if let Some(parent) = &self.parent {
            return parent.borrow().get(name);
        }

        Err(EnvironmentError::UndefinedVariable(name.into()))
    }

    fn matches_type(ty: &TypeName, value: &Value) -> bool {
        match (ty, value) {
            (_, Value::Null) => true,
            (TypeName::Int, Value::Integer(_)) => true,
            (TypeName::Float, Value::Float(_)) => true,
            (TypeName::Bool, Value::Boolean(_)) => true,
            (TypeName::String, Value::String(_)) => true,
            (TypeName::Char, Value::Character(_)) => true,
            (TypeName::Custom(expected), Value::Struct { name, .. }) => expected == name,
            _ => false,
        }
    }

    pub fn assign(&mut self, name: &str, value: Value) -> Result<(), EnvironmentError> {
        if let Some(variable) = self.variables.get_mut(name) {
            if variable.is_const {
                return Err(EnvironmentError::ConstantAssignment(name.into()));
            }

            if variable
                .ty
                .as_ref()
                .is_some_and(|ty| !Self::matches_type(ty, &value))
            {
                return Err(EnvironmentError::TypeMismatch(name.into()));
            }
            variable.value = value;
            return Ok(());
        }

        if let Some(parent) = &self.parent {
            return parent.borrow_mut().assign(name, value);
        }

        Err(EnvironmentError::UndefinedVariable(name.into()))
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}
