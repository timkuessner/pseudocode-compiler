use crate::{
    ast::{Expression, Program, Statement},
    error::{AppResult, CompileError, ErrorKind},
};

pub fn compile(program: &Program) -> AppResult<String> {
    let main = program
        .functions
        .iter()
        .find(|function| function.name == "MAIN")
        .ok_or_else(|| error("Missing MAIN function"))?;

    let Some(Statement::Return(Expression::Number(value))) = main.body.last() else {
        return Err(error(
            "MAIN must end with a return statement containing a number",
        ));
    };

    Ok(format!(
        r#".section .text

.globl MAIN
.type MAIN, @function
MAIN:
    pushq %rbp
    movq %rsp, %rbp

    movl ${value}, %eax

    popq %rbp
    ret
.size MAIN, .-MAIN

.globl _start
_start:
    call MAIN
    movl %eax, %edi
    movl $60, %eax
    syscall
"#
    ))
}

fn error(message: &str) -> CompileError {
    CompileError::new(ErrorKind::Compile, message, None)
}
