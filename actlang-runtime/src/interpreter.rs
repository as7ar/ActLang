use actlang_core::Span;
use actlang_lexer::Lexer;
use actlang_parser::{
    BinaryOperator, Expression, ExpressionKind, FunctionParameter, Literal, Program, Statement,
    StatementKind, StructField, TypeName, UnaryOperator,
};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, hash_map::DefaultHasher},
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    process::Command,
    rc::Rc,
};

use crate::{Environment, EnvironmentError, EnvironmentRef, Value};

pub type NativeFunction = Rc<dyn Fn(&[Value]) -> Result<Value, RuntimeError>>;

#[derive(Debug, Clone, PartialEq)]
enum ControlFlow {
    Normal,
    Break,
    Continue,
    Return(Value),
}

#[derive(Clone)]
struct UserFunction {
    parameters: Vec<FunctionParameter>,
    return_type: Option<TypeName>,
    body: Statement,
    namespace: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeError {
    pub message: String,
    pub span: Span,
}

impl RuntimeError {
    pub fn new(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span,
        }
    }

    fn from_environment(error: EnvironmentError, span: Span) -> Self {
        Self::new(format!("{error:?}"), span)
    }
}

pub struct Interpreter {
    environment: EnvironmentRef,
    functions: HashMap<Vec<String>, NativeFunction>,
    modules: HashSet<Vec<String>>,
    imports: HashMap<String, Vec<String>>,
    user_functions: HashMap<Vec<String>, UserFunction>,
    structs: HashMap<String, Vec<StructField>>,
    repositories: HashMap<String, String>,
    current_file: Option<PathBuf>,
    namespace: Vec<String>,
    loading_modules: HashSet<PathBuf>,
    loaded_modules: HashSet<PathBuf>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            environment: Environment::shared(),
            functions: HashMap::new(),
            modules: HashSet::new(),
            imports: HashMap::new(),
            user_functions: HashMap::new(),
            structs: HashMap::new(),
            repositories: HashMap::new(),
            current_file: None,
            namespace: Vec::new(),
            loading_modules: HashSet::new(),
            loaded_modules: HashSet::new(),
        }
    }

    pub fn environment(&self) -> EnvironmentRef {
        self.environment.clone()
    }

    pub fn register_function(
        &mut self,
        path: Vec<String>,
        function: impl Fn(&[Value]) -> Result<Value, RuntimeError> + 'static,
    ) {
        if path.len() > 1 {
            self.modules.insert(path[..path.len() - 1].to_vec());
        }

        self.functions.insert(path, Rc::new(function));
    }

    pub fn interpret_file(&mut self, path: impl AsRef<Path>) -> Result<(), RuntimeError> {
        let path = fs::canonicalize(path.as_ref()).map_err(|error| {
            RuntimeError::new(
                format!("Failed to resolve source file: {error}"),
                Span::new(0, 0),
            )
        })?;
        let source = fs::read_to_string(&path).map_err(|error| {
            RuntimeError::new(
                format!("Failed to read '{}': {error}", path.display()),
                Span::new(0, 0),
            )
        })?;
        let program = Self::parse_source(&source)?;
        let previous = self.current_file.replace(path);
        let result = self.interpret(&program);
        self.current_file = previous;
        result
    }

    fn parse_source(source: &str) -> Result<Program, RuntimeError> {
        let tokens = Lexer::tokenize(source)
            .into_iter()
            .map(|token| {
                token.map_err(|span| RuntimeError::new("Lexical error in imported module", span))
            })
            .collect::<Result<Vec<_>, _>>()?;
        actlang_parser::Parser::parse(&tokens)
            .map_err(|error| RuntimeError::new(error.message, error.span))
    }

    pub fn interpret(&mut self, program: &Program) -> Result<(), RuntimeError> {
        for statement in &program.statements {
            match self.execute_statement(statement)? {
                ControlFlow::Normal => {}
                ControlFlow::Break => {
                    return Err(RuntimeError::new(
                        "break used outside a loop",
                        statement.span,
                    ));
                }
                ControlFlow::Continue => {
                    return Err(RuntimeError::new(
                        "continue used outside a loop",
                        statement.span,
                    ));
                }
                ControlFlow::Return(_) => {
                    return Err(RuntimeError::new(
                        "return used outside a function",
                        statement.span,
                    ));
                }
            }
        }

        Ok(())
    }

    pub fn evaluate(&mut self, expression: &Expression) -> Result<Value, RuntimeError> {
        match &expression.kind {
            ExpressionKind::Literal(literal) => Ok(match literal {
                Literal::Integer(value) => Value::Integer(*value),
                Literal::Float(value) => Value::Float(*value),
                Literal::Boolean(value) => Value::Boolean(*value),
                Literal::String(value) => Value::String(value.clone()),
                Literal::Character(value) => Value::Character(*value),
                Literal::Null => Value::Null,
            }),

            ExpressionKind::Identifier(name) => self
                .environment
                .borrow()
                .get(name)
                .map_err(|error| RuntimeError::from_environment(error, expression.span.clone())),

            ExpressionKind::Unary { operator, operand } => {
                let value = self.evaluate(operand)?;

                match operator {
                    UnaryOperator::Negate => match value {
                        Value::Integer(value) => {
                            value.checked_neg().map(Value::Integer).ok_or_else(|| {
                                RuntimeError::new("Integer overflow", expression.span.clone())
                            })
                        }
                        Value::Float(value) => Ok(Value::Float(-value)),
                        _ => Err(RuntimeError::new(
                            "Unary '-' requires a numeric value",
                            expression.span.clone(),
                        )),
                    },

                    UnaryOperator::Not => Ok(Value::Boolean(!value.is_truthy())),
                    UnaryOperator::BitNot => match value {
                        Value::Integer(value) => Ok(Value::Integer(!value)),
                        _ => Err(RuntimeError::new(
                            "Unary '~' requires an integer",
                            expression.span.clone(),
                        )),
                    },
                }
            }

            ExpressionKind::Binary {
                left,
                operator,
                right,
            } => {
                let left_value = self.evaluate(left)?;

                if *operator == BinaryOperator::And && !left_value.is_truthy() {
                    return Ok(Value::Boolean(false));
                }

                if *operator == BinaryOperator::Or && left_value.is_truthy() {
                    return Ok(Value::Boolean(true));
                }

                let right_value = self.evaluate(right)?;

                Self::evaluate_binary(left_value, *operator, right_value, expression.span.clone())
            }

            ExpressionKind::Assignment { name, value } => {
                let value = self.evaluate(value)?;
                self.environment
                    .borrow_mut()
                    .assign(name, value.clone())
                    .map_err(|error| RuntimeError::from_environment(error, expression.span))?;
                Ok(value)
            }

            ExpressionKind::MemberAssignment {
                object,
                name,
                value,
            } => {
                let value = self.evaluate(value)?;
                let target = Expression {
                    kind: ExpressionKind::Member {
                        object: object.clone(),
                        name: name.clone(),
                    },
                    span: expression.span,
                };
                self.write_back(&target, value.clone(), expression.span)?;
                Ok(value)
            }

            ExpressionKind::IndexAssignment {
                object,
                index,
                value,
            } => {
                let value = self.evaluate(value)?;
                let target = Expression {
                    kind: ExpressionKind::Index {
                        object: object.clone(),
                        index: index.clone(),
                    },
                    span: expression.span,
                };
                self.write_back(&target, value.clone(), expression.span)?;
                Ok(value)
            }

            ExpressionKind::StructLiteral { name, fields } => {
                let Some(definitions) = self.structs.get(name).cloned() else {
                    return Err(RuntimeError::new(
                        format!("Unknown struct: {name}"),
                        expression.span,
                    ));
                };

                let mut values = HashMap::new();

                for (field_name, field_expression) in fields {
                    let Some(definition) =
                        definitions.iter().find(|field| field.name == *field_name)
                    else {
                        return Err(RuntimeError::new(
                            format!("Unknown struct field: {field_name}"),
                            expression.span,
                        ));
                    };

                    if values.contains_key(field_name) {
                        return Err(RuntimeError::new(
                            format!("Duplicate struct field: {field_name}"),
                            expression.span,
                        ));
                    }

                    let value = self.evaluate(field_expression)?;

                    if !Self::matches_type(&definition.ty, &value) {
                        return Err(RuntimeError::new(
                            format!(
                                "Invalid value for field '{}': expected '{}', received '{}'",
                                field_name,
                                Self::type_name(&definition.ty),
                                value.type_name()
                            ),
                            expression.span,
                        ));
                    }

                    values.insert(field_name.clone(), value);
                }

                for definition in &definitions {
                    if !values.contains_key(&definition.name) {
                        return Err(RuntimeError::new(
                            format!("Missing struct field: {}", definition.name),
                            expression.span,
                        ));
                    }
                }

                Ok(Value::Struct {
                    name: name.clone(),
                    fields: values,
                })
            }

            ExpressionKind::Array(values) => {
                let mut evaluated = Vec::with_capacity(values.len());
                for value in values {
                    evaluated.push(self.evaluate(value)?);
                }
                Ok(Value::Array(evaluated))
            }

            ExpressionKind::Index { object, index } => {
                let object = self.evaluate(object)?;
                let index = self.evaluate(index)?;
                let Value::Integer(index) = index else {
                    return Err(RuntimeError::new(
                        "Array index must be an integer",
                        expression.span,
                    ));
                };
                let index = usize::try_from(index).map_err(|_| {
                    RuntimeError::new("Array index cannot be negative", expression.span)
                })?;
                match object {
                    Value::Array(values) => values.get(index).cloned().ok_or_else(|| {
                        RuntimeError::new("Array index out of bounds", expression.span)
                    }),
                    Value::String(value) => value
                        .chars()
                        .nth(index)
                        .map(Value::Character)
                        .ok_or_else(|| {
                            RuntimeError::new("String index out of bounds", expression.span)
                        }),
                    _ => Err(RuntimeError::new(
                        "Indexing requires an array or string",
                        expression.span,
                    )),
                }
            }

            ExpressionKind::Member { object, name } => {
                let object = self.evaluate(object)?;
                match object {
                    Value::Struct { fields, .. } => fields.get(name).cloned().ok_or_else(|| {
                        RuntimeError::new(format!("Unknown struct field: {name}"), expression.span)
                    }),
                    _ => Err(RuntimeError::new(
                        "Member access requires a struct value",
                        expression.span,
                    )),
                }
            }

            ExpressionKind::Call { callee, arguments } => {
                let mut resolved_path = callee.clone();

                if let Some(module_path) = self.imports.get(&callee[0]) {
                    resolved_path = module_path
                        .iter()
                        .cloned()
                        .chain(callee.iter().skip(1).cloned())
                        .collect();
                }

                let mut values = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    values.push(self.evaluate(argument)?);
                }

                if let Some(function) = self.functions.get(&resolved_path).cloned() {
                    return function(&values).map_err(|mut error| {
                        error.span = expression.span;
                        error
                    });
                }

                if resolved_path.len() == 1 {
                    if let Some(fields) = self.structs.get(&resolved_path[0]).cloned() {
                        if fields.len() != values.len() {
                            return Err(RuntimeError::new(
                                format!(
                                    "Expected {} fields but received {}",
                                    fields.len(),
                                    values.len()
                                ),
                                expression.span,
                            ));
                        }
                        let mut values_by_name = HashMap::new();
                        for (field, value) in fields.iter().zip(values) {
                            if !Self::matches_type(&field.ty, &value) {
                                return Err(RuntimeError::new(
                                    format!(
                                        "Invalid value for field '{}': expected '{}', received '{}'",
                                        field.name,
                                        Self::type_name(&field.ty),
                                        value.type_name()
                                    ),
                                    expression.span,
                                ));
                            }
                            values_by_name.insert(field.name.clone(), value);
                        }
                        return Ok(Value::Struct {
                            name: resolved_path[0].clone(),
                            fields: values_by_name,
                        });
                    }
                }

                if !self.user_functions.contains_key(&resolved_path) && !self.namespace.is_empty() {
                    let mut local_path = self.namespace.clone();
                    local_path.extend(callee.iter().cloned());
                    if self.user_functions.contains_key(&local_path) {
                        resolved_path = local_path;
                    }
                }

                let function = self
                    .user_functions
                    .get(&resolved_path)
                    .cloned()
                    .ok_or_else(|| {
                        RuntimeError::new(
                            format!("Unknown function: {}", resolved_path.join(".")),
                            expression.span,
                        )
                    })?;

                if values.len() != function.parameters.len() {
                    return Err(RuntimeError::new(
                        format!(
                            "Expected {} arguments but received {}",
                            function.parameters.len(),
                            values.len()
                        ),
                        expression.span,
                    ));
                }

                let previous = self.environment.clone();
                let previous_namespace =
                    std::mem::replace(&mut self.namespace, function.namespace.clone());
                self.environment =
                    Rc::new(RefCell::new(Environment::with_parent(previous.clone())));
                let result = (|| {
                    for (parameter, value) in function.parameters.iter().zip(values) {
                        if let Some(ty) = &parameter.ty {
                            if !Self::matches_type(ty, &value) {
                                return Err(RuntimeError::new(
                                    format!(
                                        "Invalid argument type for '{}': expected '{}', received '{}'",
                                        parameter.name,
                                        Self::type_name(ty),
                                        value.type_name()
                                    ),
                                    expression.span,
                                ));
                            }
                        }
                        self.environment
                            .borrow_mut()
                            .define_typed(
                                parameter.name.clone(),
                                value,
                                false,
                                parameter.ty.clone(),
                            )
                            .map_err(|error| {
                                RuntimeError::from_environment(error, expression.span)
                            })?;
                    }

                    let value = match self.execute_statement(&function.body)? {
                        ControlFlow::Normal => Value::Null,
                        ControlFlow::Return(value) => value,
                        ControlFlow::Break | ControlFlow::Continue => {
                            return Err(RuntimeError::new(
                                "Loop control escaped function body",
                                expression.span,
                            ));
                        }
                    };

                    if let Some(ty) = &function.return_type {
                        if !Self::matches_type(ty, &value) {
                            return Err(RuntimeError::new(
                                format!(
                                    "Invalid return type: expected '{}', received '{}'",
                                    Self::type_name(ty),
                                    value.type_name()
                                ),
                                expression.span,
                            ));
                        }
                    }

                    Ok(value)
                })();
                self.environment = previous;
                self.namespace = previous_namespace;
                result
            }
        }
    }

    pub fn register_module(&mut self, path: Vec<String>) {
        self.modules.insert(path);
    }

    fn execute_statement(&mut self, statement: &Statement) -> Result<ControlFlow, RuntimeError> {
        match &statement.kind {
            StatementKind::Define { url, alias } => {
                let normalized = url.trim_end_matches('/').trim_end_matches(".git");
                let parts: Vec<_> = normalized
                    .trim_start_matches("https://")
                    .trim_start_matches("http://")
                    .split('/')
                    .collect();
                if (!normalized.starts_with("https://github.com/")
                    && !normalized.starts_with("http://github.com/"))
                    || parts.len() != 3
                    || parts.iter().any(|part| part.is_empty())
                {
                    return Err(RuntimeError::new(
                        "Expected a GitHub repository URL in owner/repository format",
                        statement.span,
                    ));
                }
                if self
                    .repositories
                    .insert(alias.clone(), normalized.to_string())
                    .is_some()
                {
                    return Err(RuntimeError::new(
                        format!("Repository alias already defined: {alias}"),
                        statement.span,
                    ));
                }
            }
            StatementKind::Import { path, alias } => {
                let name = alias
                    .clone()
                    .unwrap_or_else(|| path.last().cloned().unwrap_or_default());
                if self.imports.contains_key(&name) {
                    return Err(RuntimeError::new(
                        format!("Module alias already imported: {name}"),
                        statement.span,
                    ));
                }
                if self.modules.contains(path) {
                    self.imports.insert(name, path.clone());
                } else {
                    let (module_file, mut namespace) =
                        self.resolve_module_path(path, statement.span)?;
                    if alias.is_some() {
                        namespace = vec![name.clone()];
                    }
                    self.imports.insert(name, namespace.clone());
                    if !self.loading_modules.contains(&module_file)
                        && !self.loaded_modules.contains(&module_file)
                    {
                        self.loading_modules.insert(module_file.clone());
                        let loaded = (|| {
                            let source = fs::read_to_string(&module_file).map_err(|error| {
                                RuntimeError::new(
                                    format!(
                                        "Failed to read module '{}': {error}",
                                        module_file.display()
                                    ),
                                    statement.span,
                                )
                            })?;
                            let program = Self::parse_source(&source)?;
                            let previous_file = self.current_file.replace(module_file.clone());
                            let previous_namespace =
                                std::mem::replace(&mut self.namespace, namespace);
                            let result = self.interpret(&program);
                            self.namespace = previous_namespace;
                            self.current_file = previous_file;
                            result
                        })();
                        self.loading_modules.remove(&module_file);
                        loaded?;
                        self.loaded_modules.insert(module_file);
                    }
                }
            }
            StatementKind::VariableDeclaration {
                name,
                initializer,
                is_const,
                ty,
                ..
            } => {
                if *is_const && initializer.is_none() {
                    return Err(RuntimeError::new(
                        "Constant variables require an initializer",
                        statement.span.clone(),
                    ));
                }

                let value = match initializer {
                    Some(expression) => self.evaluate(expression)?,
                    None => Value::Null,
                };

                if let Some(ty) = ty {
                    if !Self::matches_type(ty, &value) {
                        return Err(RuntimeError::new(
                            format!(
                                "Expected '{}' but received '{}'",
                                Self::type_name(ty),
                                value.type_name()
                            ),
                            statement.span,
                        ));
                    }
                }

                self.environment
                    .borrow_mut()
                    .define_typed(name.clone(), value, *is_const, ty.clone())
                    .map_err(|error| {
                        RuntimeError::from_environment(error, statement.span.clone())
                    })?;
            }

            StatementKind::Expression(expression) => {
                self.evaluate(expression)?;
            }

            StatementKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let flow = if self.evaluate(condition)?.is_truthy() {
                    self.execute_statement(then_branch)?
                } else if let Some(else_branch) = else_branch {
                    self.execute_statement(else_branch)?
                } else {
                    ControlFlow::Normal
                };
                if flow != ControlFlow::Normal {
                    return Ok(flow);
                }
            }

            StatementKind::Match { value, arms } => {
                let value = self.evaluate(value)?;

                for arm in arms {
                    let matched = match &arm.pattern {
                        Some(pattern) => {
                            let pattern_value = self.evaluate(pattern)?;
                            self.values_equal(&value, &pattern_value)
                        }
                        None => true,
                    };

                    if matched {
                        return self.execute_statement(&arm.body);
                    }
                }
            }

            StatementKind::While { condition, body } => {
                while self.evaluate(condition)?.is_truthy() {
                    match self.execute_statement(body)? {
                        ControlFlow::Normal | ControlFlow::Continue => {}
                        ControlFlow::Break => break,
                        flow @ ControlFlow::Return(_) => return Ok(flow),
                    }
                }
            }

            StatementKind::For {
                name,
                iterable,
                body,
            } => {
                let value = self.evaluate(iterable)?;
                let values = match value {
                    Value::String(value) => value.chars().map(Value::Character).collect(),
                    Value::Array(values) => values,
                    _ => {
                        return Err(RuntimeError::new(
                            "for-in requires an array or string iterable",
                            statement.span,
                        ));
                    }
                };
                for value in values {
                    let previous = self.environment.clone();
                    self.environment =
                        Rc::new(RefCell::new(Environment::with_parent(previous.clone())));
                    let result = self
                        .environment
                        .borrow_mut()
                        .define(name.clone(), value, false);
                    if let Err(error) = result {
                        self.environment = previous;
                        return Err(RuntimeError::from_environment(error, statement.span));
                    }
                    let flow = self.execute_statement(body);
                    self.environment = previous;
                    match flow? {
                        ControlFlow::Normal | ControlFlow::Continue => {}
                        ControlFlow::Break => break,
                        flow @ ControlFlow::Return(_) => return Ok(flow),
                    }
                }
            }

            StatementKind::Break => return Ok(ControlFlow::Break),
            StatementKind::Continue => return Ok(ControlFlow::Continue),
            StatementKind::Return(value) => {
                let value = match value {
                    Some(expression) => self.evaluate(expression)?,
                    None => Value::Null,
                };
                return Ok(ControlFlow::Return(value));
            }
            StatementKind::Struct { name, fields } => {
                if self.structs.contains_key(name) {
                    return Err(RuntimeError::new(
                        format!("Struct already declared: {name}"),
                        statement.span,
                    ));
                }
                self.structs.insert(name.clone(), fields.clone());
            }
            StatementKind::Function {
                name,
                parameters,
                return_type,
                body,
            } => {
                let mut path = self.namespace.clone();
                path.push(name.clone());
                if self.user_functions.contains_key(&path) {
                    return Err(RuntimeError::new(
                        format!("Function already declared: {name}"),
                        statement.span,
                    ));
                }
                self.user_functions.insert(
                    path,
                    UserFunction {
                        parameters: parameters.clone(),
                        return_type: return_type.clone(),
                        body: (**body).clone(),
                        namespace: self.namespace.clone(),
                    },
                );
            }

            StatementKind::Block(statements) => {
                return self.execute_block(statements);
            }
        }

        Ok(ControlFlow::Normal)
    }

    fn resolve_module_path(
        &self,
        path: &[String],
        span: Span,
    ) -> Result<(PathBuf, Vec<String>), RuntimeError> {
        let (base, segments, namespace) = if let Some(repository) = self.repositories.get(&path[0])
        {
            (
                Self::repository_cache(repository, span)?,
                path[1..].to_vec(),
                vec![path.last().cloned().unwrap_or_else(|| path[0].clone())],
            )
        } else {
            let current = self.current_file.as_ref().ok_or_else(|| {
                RuntimeError::new("Relative imports require a source file context", span)
            })?;
            let mut segments = path.to_vec();
            if segments.first().is_some_and(|part| part == ".") {
                segments.remove(0);
            }
            (
                current
                    .parent()
                    .unwrap_or_else(|| Path::new("."))
                    .to_path_buf(),
                segments,
                vec![path.last().cloned().unwrap_or_default()],
            )
        };
        let mut target = base;
        for segment in segments {
            target.push(segment);
        }
        let candidates = [
            target.with_extension("gear"),
            target.join("mod.act"),
            target.join("main.act"),
        ];
        let file = candidates
            .into_iter()
            .find(|candidate| candidate.is_file())
            .ok_or_else(|| {
                RuntimeError::new(
                    format!("Module source not found: {}", target.display()),
                    span,
                )
            })?;
        let file = fs::canonicalize(&file).unwrap_or(file);
        Ok((file, namespace))
    }

    fn repository_cache(repository: &str, span: Span) -> Result<PathBuf, RuntimeError> {
        let mut hasher = DefaultHasher::new();
        repository.hash(&mut hasher);
        let root = std::env::var_os("ACTLANG_MODULE_CACHE")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("XDG_CACHE_HOME")
                    .map(|path| PathBuf::from(path).join("actlang/modules"))
            })
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|path| PathBuf::from(path).join(".cache/actlang/modules"))
            })
            .unwrap_or_else(|| std::env::temp_dir().join("actlang/modules"));
        let destination = root.join(format!("{:016x}", hasher.finish()));
        if destination.join(".git").is_dir() {
            return Ok(destination);
        }
        fs::create_dir_all(&root).map_err(|error| {
            RuntimeError::new(format!("Failed to create module cache: {error}"), span)
        })?;
        if destination.exists() {
            fs::remove_dir_all(&destination).map_err(|error| {
                RuntimeError::new(
                    format!("Failed to clear incomplete module cache: {error}"),
                    span,
                )
            })?;
        }
        let output = Command::new("git")
            .args([
                "clone",
                "--depth",
                "1",
                repository,
                destination.to_string_lossy().as_ref(),
            ])
            .output()
            .map_err(|error| RuntimeError::new(format!("Failed to execute git: {error}"), span))?;
        if !output.status.success() {
            return Err(RuntimeError::new(
                format!(
                    "Git clone failed: {}",
                    String::from_utf8_lossy(&output.stderr)
                ),
                span,
            ));
        }
        Ok(destination)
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

    fn type_name(ty: &TypeName) -> &str {
        match ty {
            TypeName::Int => "int",
            TypeName::Float => "float",
            TypeName::Bool => "bool",
            TypeName::String => "string",
            TypeName::Char => "char",
            TypeName::Custom(name) => name,
        }
    }

    fn values_equal(&self, left: &Value, right: &Value) -> bool {
        left == right
    }

    fn write_back(
        &mut self,
        target: &Expression,
        value: Value,
        span: Span,
    ) -> Result<(), RuntimeError> {
        match &target.kind {
            ExpressionKind::Identifier(name) => self
                .environment
                .borrow_mut()
                .assign(name, value)
                .map_err(|error| RuntimeError::from_environment(error, span)),
            ExpressionKind::Member { object, name } => {
                let current = self.evaluate(object)?;
                let Value::Struct {
                    name: struct_name,
                    mut fields,
                } = current
                else {
                    return Err(RuntimeError::new(
                        "Member assignment requires a struct value",
                        span,
                    ));
                };
                let Some(definition) = self
                    .structs
                    .get(&struct_name)
                    .and_then(|definitions| definitions.iter().find(|field| field.name == *name))
                else {
                    return Err(RuntimeError::new(
                        format!("Unknown struct field: {name}"),
                        span,
                    ));
                };
                if !Self::matches_type(&definition.ty, &value) {
                    return Err(RuntimeError::new(
                        format!(
                            "Invalid value for field '{}': expected '{}', received '{}'",
                            name,
                            Self::type_name(&definition.ty),
                            value.type_name()
                        ),
                        span,
                    ));
                }
                fields.insert(name.clone(), value);
                self.write_back(
                    object,
                    Value::Struct {
                        name: struct_name,
                        fields,
                    },
                    span,
                )
            }
            ExpressionKind::Index { object, index } => {
                let index_value = self.evaluate(index)?;
                let Value::Integer(index) = index_value else {
                    return Err(RuntimeError::new("Array index must be an integer", span));
                };
                let index = usize::try_from(index)
                    .map_err(|_| RuntimeError::new("Array index cannot be negative", span))?;
                let current = self.evaluate(object)?;
                let Value::Array(mut values) = current else {
                    return Err(RuntimeError::new(
                        "Indexed assignment requires an array",
                        span,
                    ));
                };
                let Some(slot) = values.get_mut(index) else {
                    return Err(RuntimeError::new("Array index out of bounds", span));
                };
                *slot = value;
                self.write_back(object, Value::Array(values), span)
            }
            _ => Err(RuntimeError::new("Invalid assignment target", span)),
        }
    }

    fn execute_block(&mut self, statements: &[Statement]) -> Result<ControlFlow, RuntimeError> {
        let previous = self.environment.clone();

        self.environment = Rc::new(RefCell::new(Environment::with_parent(previous.clone())));

        let result = (|| {
            for statement in statements {
                let flow = self.execute_statement(statement)?;
                if flow != ControlFlow::Normal {
                    return Ok(flow);
                }
            }

            Ok(ControlFlow::Normal)
        })();

        self.environment = previous;

        result
    }

    fn evaluate_binary(
        left: Value,
        operator: BinaryOperator,
        right: Value,
        span: Span,
    ) -> Result<Value, RuntimeError> {
        use BinaryOperator::*;

        match operator {
            Add => match (left, right) {
                (Value::Integer(a), Value::Integer(b)) => a
                    .checked_add(b)
                    .map(Value::Integer)
                    .ok_or_else(|| RuntimeError::new("Integer overflow", span)),
                (Value::String(mut a), Value::String(b)) => {
                    a.push_str(&b);
                    Ok(Value::String(a))
                }
                (a, b) => Self::numeric_operation(a, b, operator, span),
            },

            Subtract | Multiply | Divide | Modulo => {
                Self::numeric_operation(left, right, operator, span)
            }

            Assign => Err(RuntimeError::new("Invalid assignment operator", span)),
            Equal => Ok(Value::Boolean(left == right)),
            NotEqual => Ok(Value::Boolean(left != right)),

            Less | LessEqual | Greater | GreaterEqual => {
                let ordering = Self::compare_values(&left, &right)
                    .ok_or_else(|| RuntimeError::new("Values cannot be compared", span.clone()))?;

                let result = match operator {
                    Less => ordering.is_lt(),
                    LessEqual => !ordering.is_gt(),
                    Greater => ordering.is_gt(),
                    GreaterEqual => !ordering.is_lt(),
                    _ => unreachable!(),
                };

                Ok(Value::Boolean(result))
            }

            And | Or => Ok(Value::Boolean(right.is_truthy())),
            BitAnd | BitOr | BitXor | ShiftLeft | ShiftRight => {
                let (Value::Integer(a), Value::Integer(b)) = (left, right) else {
                    return Err(RuntimeError::new(
                        "Bitwise operators require integer values",
                        span,
                    ));
                };
                let value = match operator {
                    BitAnd => Some(a & b),
                    BitOr => Some(a | b),
                    BitXor => Some(a ^ b),
                    ShiftLeft => u32::try_from(b).ok().and_then(|shift| a.checked_shl(shift)),
                    ShiftRight => u32::try_from(b).ok().and_then(|shift| a.checked_shr(shift)),
                    _ => unreachable!(),
                };
                value
                    .map(Value::Integer)
                    .ok_or_else(|| RuntimeError::new("Invalid shift amount", span))
            }
        }
    }

    fn numeric_operation(
        left: Value,
        right: Value,
        operator: BinaryOperator,
        span: Span,
    ) -> Result<Value, RuntimeError> {
        use BinaryOperator::*;

        match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => {
                let result = match operator {
                    Add => a.checked_add(b),
                    Subtract => a.checked_sub(b),
                    Multiply => a.checked_mul(b),
                    Divide => a.checked_div(b),
                    Modulo => a.checked_rem(b),
                    _ => unreachable!(),
                };

                result
                    .map(Value::Integer)
                    .ok_or_else(|| RuntimeError::new("Integer overflow or division by zero", span))
            }

            (a, b) => {
                let a = Self::to_float(a).ok_or_else(|| {
                    RuntimeError::new("Operator requires numeric values", span.clone())
                })?;

                let b = Self::to_float(b).ok_or_else(|| {
                    RuntimeError::new("Operator requires numeric values", span.clone())
                })?;

                if matches!(operator, Divide | Modulo) && b == 0.0 {
                    return Err(RuntimeError::new("Division by zero", span));
                }

                let result = match operator {
                    Add => a + b,
                    Subtract => a - b,
                    Multiply => a * b,
                    Divide => a / b,
                    Modulo => a % b,
                    _ => unreachable!(),
                };

                Ok(Value::Float(result))
            }
        }
    }

    fn to_float(value: Value) -> Option<f64> {
        match value {
            Value::Integer(value) => Some(value as f64),
            Value::Float(value) => Some(value),
            _ => None,
        }
    }

    fn compare_values(left: &Value, right: &Value) -> Option<std::cmp::Ordering> {
        match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => Some(a.cmp(b)),
            (Value::String(a), Value::String(b)) => Some(a.cmp(b)),
            (Value::Character(a), Value::Character(b)) => Some(a.cmp(b)),
            (a, b) => {
                let a = Self::to_float(a.clone())?;
                let b = Self::to_float(b.clone())?;

                a.partial_cmp(&b)
            }
        }
    }
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}
