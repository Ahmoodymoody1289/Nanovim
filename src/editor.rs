use std::fs;
use std::io;

use crossterm::cursor::MoveTo;
use crossterm::event::{poll, read, Event, KeyCode, KeyModifiers};
use crossterm::style::{Print, Stylize};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, Clear, ClearType, EnterAlternateScreen,
    LeaveAlternateScreen,
};

use crossterm::ExecutableCommand;

use crate::syntax::c::c::{CSyntax, Token as CToken};
use crate::syntax::cpp::cpp::{CPPSyntax, Token as CPPToken};
use crate::syntax::csharp::csharp::{CSharpSyntax, Token as CSharpToken};
use crate::syntax::rust::rust::{RustSyntax, Token as RustToken};

enum Syntax {
    Rust(RustSyntax),
    C(CSyntax),
    CPP(CPPSyntax),
    CSharp(CSharpSyntax),
}

pub struct Editor {
    lines: Vec<String>,
    filepath: String,
    cursor_x: usize,
    cursor_y: usize,
    scroll_offset_y: usize,
    syntax: Syntax,
}

impl Editor {
    pub fn new(filepath: String) -> Self {
        let mut lines = Vec::new();

        // Try to read existing file
        if let Ok(content) = fs::read_to_string(&filepath) {
            if content.is_empty() {
                lines.push(String::new());
            } else {
                for line in content.lines() {
                    lines.push(line.to_string());
                }
            }
        } else {
            // File doesn't exist or can't be read
            lines.push(String::new());
        }

        let syntax = if filepath.ends_with(".c") || filepath.ends_with(".h") {
            Syntax::C(CSyntax::new().expect("Failed to load C syntax"))
        } else if filepath.ends_with(".cpp")
            || filepath.ends_with(".cc")
            || filepath.ends_with(".cxx")
            || filepath.ends_with(".hpp")
            || filepath.ends_with(".hh")
            || filepath.ends_with(".hxx")
        {
            Syntax::CPP(CPPSyntax::new().expect("Failed to load C++ syntax"))
        } else if filepath.ends_with(".cs") {
            Syntax::CSharp(
                CSharpSyntax::new()
                    .expect("Failed to load C# syntax"),
            )
        } else {
            Syntax::Rust(RustSyntax::new().expect("Failed to load Rust syntax"))
        };

        Self {
            lines,
            filepath,
            cursor_x: 0,
            cursor_y: 0,
            scroll_offset_y: 0,
            syntax,
        }
    }

    // Save buffer to file
    pub fn save_file(&self) -> std::io::Result<()> {
        let content = self.lines.join("\n");
        fs::write(&self.filepath, &content)
    }

    fn get_visible_lines(&self) -> usize {
        12
    }

    fn ensure_cursor_visible(&mut self) {
        if self.cursor_y >= self.scroll_offset_y + self.get_visible_lines() {
            self.scroll_offset_y =
                self.cursor_y - self.get_visible_lines() + 1;
        }

        if self.cursor_y < self.scroll_offset_y {
            self.scroll_offset_y = self.cursor_y;
        }
    }

    fn get_screen_row(&self, line_index: usize) -> u16 {
        let relative = line_index - self.scroll_offset_y;
        3u16 + relative as u16
    }

    fn get_column_offset(&self, line_index: usize) -> u16 {
        let prefix = format!("{}: ", line_index);
        prefix.len() as u16
    }

    // Render one line using syntax highlighting
    fn render_line(&self, line: &str) -> std::io::Result<()> {
        match &self.syntax {
            Syntax::Rust(syntax) => {
                let tokens = syntax.tokenize(line);

                for token in tokens {
                    match token {
                        RustToken::Keyword(text) => {
                            io::stdout().execute(Print(text.blue().bold()))?;
                        }

                        RustToken::Type(text) => {
                            io::stdout().execute(Print(text.cyan()))?;
                        }

                        RustToken::Boolean(text) => {
                            io::stdout()
                                .execute(Print(text.magenta().bold()))?;
                        }

                        RustToken::Operator(text) => {
                            io::stdout().execute(Print(text.yellow()))?;
                        }

                        RustToken::Comment(text) => {
                            io::stdout()
                                .execute(Print(text.green().dim()))?;
                        }

                        RustToken::String(text) => {
                            io::stdout().execute(Print(text.red()))?;
                        }

                        RustToken::Text(text) => {
                            io::stdout().execute(Print(text))?;
                        }

                        RustToken::Macro(text) => {
                            io::stdout()
                                .execute(Print(text.magenta().bold()))?;
                        }
                    }
                }
            }

            Syntax::C(syntax) => {
                let tokens = syntax.tokenize(line);

                for token in tokens {
                    match token {
                        CToken::Keyword(text) => {
                            io::stdout().execute(Print(text.blue().bold()))?;
                        }

                        CToken::Type(text) => {
                            io::stdout().execute(Print(text.cyan()))?;
                        }

                        CToken::Boolean(text) => {
                            io::stdout()
                                .execute(Print(text.magenta().bold()))?;
                        }

                        CToken::Preprocessor(text) => {
                            io::stdout()
                                .execute(Print(text.magenta().bold()))?;
                        }

                        CToken::Operator(text) => {
                            io::stdout().execute(Print(text.yellow()))?;
                        }

                        CToken::Comment(text) => {
                            io::stdout()
                                .execute(Print(text.green().dim()))?;
                        }

                        CToken::String(text) => {
                            io::stdout().execute(Print(text.red()))?;
                        }

                        CToken::Text(text) => {
                            io::stdout().execute(Print(text))?;
                        }
                    }
                }
            }

            Syntax::CPP(syntax) => {
                let tokens = syntax.tokenize(line);

                for token in tokens {
                    match token {
                        CPPToken::Keyword(text) => {
                            io::stdout().execute(Print(text.blue().bold()))?;
                        }

                        CPPToken::Type(text) => {
                            io::stdout().execute(Print(text.cyan()))?;
                        }

                        CPPToken::Boolean(text) => {
                            io::stdout()
                                .execute(Print(text.magenta().bold()))?;
                        }

                        CPPToken::Preprocessor(text) => {
                            io::stdout()
                                .execute(Print(text.magenta().bold()))?;
                        }

                        CPPToken::Operator(text) => {
                            io::stdout().execute(Print(text.yellow()))?;
                        }

                        CPPToken::Comment(text) => {
                            io::stdout()
                                .execute(Print(text.green().dim()))?;
                        }

                        CPPToken::String(text) => {
                            io::stdout().execute(Print(text.red()))?;
                        }

                        CPPToken::Text(text) => {
                            io::stdout().execute(Print(text))?;
                        }
                    }
                }
            }

            Syntax::CSharp(syntax) => {
                let tokens = syntax.tokenize(line);

                for token in tokens {
                    match token {
                        CSharpToken::Keyword(text) => {
                            io::stdout().execute(Print(text.blue().bold()))?;
                        }

                        CSharpToken::Type(text) => {
                            io::stdout().execute(Print(text.cyan()))?;
                        }

                        CSharpToken::Boolean(text) => {
                            io::stdout()
                                .execute(Print(text.magenta().bold()))?;
                        }

                        CSharpToken::Preprocessor(text) => {
                            io::stdout()
                                .execute(Print(text.magenta().bold()))?;
                        }

                        CSharpToken::Operator(text) => {
                            io::stdout().execute(Print(text.yellow()))?;
                        }

                        CSharpToken::Comment(text) => {
                            io::stdout()
                                .execute(Print(text.green().dim()))?;
                        }

                        CSharpToken::String(text) => {
                            io::stdout().execute(Print(text.red()))?;
                        }

                        CSharpToken::Text(text) => {
                            io::stdout().execute(Print(text))?;
                        }
                    }
                }
            }
        }

        Ok(())
    }

    // Render the entire editor screen
    pub fn render(&self) -> std::io::Result<()> {
        let mut stdout = io::stdout();

        stdout.execute(Clear(ClearType::All))?;

        // Header
        stdout.execute(MoveTo(0, 0))?;
        stdout.execute(Print(format!(
            "Nanovim: {}",
            self.filepath
        )))?;

        stdout.execute(MoveTo(0, 1))?;
        stdout.execute(Print(format!(
            "Lines: {} | View: {}-{}",
            self.lines.len(),
            self.scroll_offset_y,
            self.scroll_offset_y + self.get_visible_lines()
        )))?;

        stdout.execute(MoveTo(0, 2))?;
        stdout.execute(Print("--- Buffer Content ---"))?;

        // Visible lines
        let start = self.scroll_offset_y;
        let end = std::cmp::min(
            start + self.get_visible_lines(),
            self.lines.len(),
        );

        for line_index in start..end {
            let screen_row = self.get_screen_row(line_index);

            stdout.execute(MoveTo(0, screen_row))?;

            // Line number
            stdout.execute(Print(format!("{}: ", line_index)))?;

            // Syntax-highlighted line
            self.render_line(&self.lines[line_index])?;
        }

        // Put cursor at the correct position
        let cursor_screen_row = self.get_screen_row(self.cursor_y);

        let cursor_column =
            self.get_column_offset(self.cursor_y) + self.cursor_x as u16;

        stdout.execute(MoveTo(cursor_column, cursor_screen_row))?;

        Ok(())
    }

    pub fn move_up(&mut self) {
        if self.cursor_y > 0 {
            self.cursor_y -= 1;

            // Keep cursor from going past the end of the new line
            if let Some(line) = self.lines.get(self.cursor_y) {
                self.cursor_x = self.cursor_x.min(line.chars().count());
            }

            self.ensure_cursor_visible();
        }
    }

    pub fn move_down(&mut self) {
        if self.cursor_y < self.lines.len().saturating_sub(1) {
            self.cursor_y += 1;

            // Keep cursor from going past the end of the new line
            if let Some(line) = self.lines.get(self.cursor_y) {
                self.cursor_x = self.cursor_x.min(line.chars().count());
            }

            self.ensure_cursor_visible();
        }
    }

    pub fn move_left(&mut self) {
        if self.cursor_x > 0 {
            self.cursor_x -= 1;
        }
    }

    pub fn move_right(&mut self) {
        if let Some(line) = self.lines.get(self.cursor_y) {
            if self.cursor_x < line.chars().count() {
                self.cursor_x += 1;
            }
        }
    }

    pub fn insert_char(&mut self, c: char) {
        if let Some(line) = self.lines.get_mut(self.cursor_y) {
            let char_pos = self.cursor_x;

            if char_pos >= line.chars().count() {
                line.push(c);
            } else {
                let mut new_line = String::new();

                for (i, ch) in line.chars().enumerate() {
                    if i == char_pos {
                        new_line.push(c);
                    }

                    new_line.push(ch);
                }

                *line = new_line;
            }

            self.cursor_x += 1;
        }
    }

    pub fn insert_newline(&mut self) {
        if let Some(current_line) = self.lines.get(self.cursor_y).cloned() {
            let chars: Vec<char> = current_line.chars().collect();

            let split_index = self.cursor_x.min(chars.len());

            let new_line_before =
                chars[..split_index].iter().collect();

            let new_line_after =
                chars[split_index..].iter().collect();

            self.lines[self.cursor_y] = new_line_before;

            self.lines
                .insert(self.cursor_y + 1, new_line_after);

            self.cursor_x = 0;
            self.cursor_y += 1;

            self.ensure_cursor_visible();
        }
    }

    // Delete character before the cursor
    pub fn delete_backward(&mut self) {
        if self.cursor_y == 0 && self.cursor_x == 0 {
            return;
        }

        // Join current line with previous line
        if self.cursor_x == 0 {
            if self.cursor_y == 0 {
                return;
            }

            let current_line = self.lines.remove(self.cursor_y);

            self.cursor_y -= 1;

            if let Some(prev_line) = self.lines.get_mut(self.cursor_y) {
                prev_line.push_str(&current_line);

                self.cursor_x = prev_line.chars().count();
            }

            self.ensure_cursor_visible();

            return;
        }

        // Delete character before cursor
        if let Some(line) = self.lines.get_mut(self.cursor_y) {
            let chars: Vec<char> = line.chars().collect();

            let mut new_line = String::new();

            for (i, ch) in chars.into_iter().enumerate() {
                if i != self.cursor_x - 1 {
                    new_line.push(ch);
                }
            }

            *line = new_line;

            self.cursor_x -= 1;
        }
    }

    pub fn handle_input(
        &self,
    ) -> std::io::Result<Option<(KeyCode, bool)>> {
        if poll(std::time::Duration::from_millis(100))? {
            match read()? {
                Event::Key(key_event) => Ok(Some((
                    key_event.code,
                    key_event
                        .modifiers
                        .contains(KeyModifiers::CONTROL),
                ))),

                _ => Ok(None),
            }
        } else {
            Ok(None)
        }
    }

    pub fn run(&mut self) -> std::io::Result<()> {
        enable_raw_mode()?;

        io::stdout().execute(EnterAlternateScreen)?;

        io::stdout().execute(Clear(ClearType::All))?;

        self.render()?;

        loop {
            if let Some((key, ctrl_pressed)) = self.handle_input()? {
                match key {
                    KeyCode::Esc => break,

                    KeyCode::Up => self.move_up(),

                    KeyCode::Down => self.move_down(),

                    KeyCode::Left => self.move_left(),

                    KeyCode::Right => self.move_right(),

                    KeyCode::Enter => self.insert_newline(),

                    KeyCode::Char('s') if ctrl_pressed => {
                        self.save_file()?;
                    }

                    KeyCode::Char(c) => {
                        self.insert_char(c);
                    }

                    KeyCode::Backspace => {
                        self.delete_backward();
                    }

                    _ => {}
                }

                self.render()?;
            }
        }

        io::stdout().execute(LeaveAlternateScreen)?;

        disable_raw_mode()?;

        Ok(())
    }
}

pub fn run_editor() -> io::Result<()> {
    println!("==================================");
    println!("          Nanovim Editor          ");
    println!("==================================");
    println!("Enter the file path to open or create:");

    let mut filepath = String::new();

    io::stdin().read_line(&mut filepath)?;

    let mut editor = Editor::new(filepath.trim().to_string());

    editor.run()?;

    // Save before exiting
    let _ = editor.save_file();

    Ok(())
}