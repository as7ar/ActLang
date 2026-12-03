use gearlang_runtime::{Interpreter, RuntimeError, Value};

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["stdlib".into(), "print".into()], |arguments| {
        for value in arguments {
            print!("{value}");
        }

        Ok(Value::Null)
    });
}
