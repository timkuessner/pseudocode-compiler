mod x86_64;

use crate::{ast::Program, error::AppResult};

pub fn compile(program: &Program) -> AppResult<String> {
    x86_64::linux::compile(program)
}
