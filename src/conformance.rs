use crate::{
    bytecode::{compile, Vm},
    compiler::compile_source,
    interpreter::{Interpreter, Value},
    state::FinancialState,
};
#[derive(Debug, Clone, PartialEq)]
pub struct ConformanceResult {
    pub interpreter: Result<Value, String>,
    pub fast_io: Result<Value, String>,
    pub interpreter_state: FinancialState,
    pub fast_io_state: FinancialState,
    pub interpreter_error: Option<String>,
    pub fast_io_error: Option<String>,
    pub trace_root: u64,
    pub equal: bool,
}
pub fn compare_engines(source: &str) -> Result<ConformanceResult, String> {
    let c = compile_source(source).map_err(|e| e.to_string())?;
    let a = Interpreter::new();
    let mut s1 = FinancialState::new();
    let i = a
        .interpret_atomic(&c.typed_ast, &mut s1)
        .map_err(|e| e.to_string());
    let interpreter_error = i.as_ref().err().cloned();
    let mut v = Vm::new();
    let mut s2 = FinancialState::new();
    let f = v
        .execute(&compile(&c.typed_ast), &mut s2)
        .map_err(|e| e.to_string());
    let fast_io_error = f.as_ref().err().cloned();
    let equal = i == f && s1 == s2 && interpreter_error == fast_io_error;
    Ok(ConformanceResult {
        equal,
        interpreter: i,
        fast_io: f,
        interpreter_state: s1,
        fast_io_state: s2,
        interpreter_error,
        fast_io_error,
        trace_root: v.trace.root,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn engines_agree() {
        assert!(compare_engines("2 + 3").unwrap().equal);
    }
    #[test]
    fn errors_are_compared_not_discarded() {
        let r = compare_engines("1 / 0").unwrap();
        assert!(!r.equal || r.interpreter_error.is_some());
        assert_eq!(r.interpreter_error.is_some(), r.fast_io_error.is_some());
    }
}
