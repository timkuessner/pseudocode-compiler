#[derive(Debug, Clone, Copy)]
pub struct SourceLocation {
    pub line: usize,
    pub column: usize,
    pub length: usize,
}

#[derive(Debug)]
pub struct CompileError {
    pub kind: ErrorKind,
    pub message: String,
    pub location: Option<SourceLocation>,
}

#[derive(Debug)]
pub enum ErrorKind {
    Lex,
    Parse,
    Compile,
    Build,
    Runtime,
}

impl CompileError {
    pub fn new(
        kind: ErrorKind,
        message: impl Into<String>,
        location: Option<SourceLocation>,
    ) -> Self {
        Self {
            kind,
            message: message.into(),
            location,
        }
    }

    pub fn report(&self, source: &str) {
        let kind = match self.kind {
            ErrorKind::Lex => "lex error",
            ErrorKind::Parse => "parse error",
            ErrorKind::Compile => "compile error",
            ErrorKind::Build => "build error",
            ErrorKind::Runtime => "runtime error",
        };

        eprintln!("{kind}: {}", self.message);

        let Some(location) = &self.location else {
            return;
        };

        let Some(line) = source.lines().nth(location.line - 1) else {
            return;
        };

        let line_number = location.line.to_string();
        let padding = " ".repeat(line_number.len());

        eprintln!(" {padding} --> line {}", location.line);
        eprintln!(" {padding} |");
        eprintln!(" {} | {line}", location.line);

        let column = location.column.saturating_sub(1);
        let length = location.length.max(1);

        eprintln!(" {padding} | {}{}", " ".repeat(column), "^".repeat(length));
    }
}

pub type AppResult<T> = Result<T, CompileError>;
