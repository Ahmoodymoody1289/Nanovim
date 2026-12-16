use std::fs;
use std::io;

use crossterm::cursor::MoveTo;
use crossterm::event::{Event, KeyCode, KeyModifiers, poll, read};
use crossterm::style::{Color, Print, ResetColor, Stylize};
use crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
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

#[derive(Clone)]
struct EditorSnapshot {
    lines: Vec<String>,
    cursor_x: usize,
    cursor_y: usize,
}

enum Prompt {
    Search(String),
    OpenFile(String),
}

pub struct Editor {
    lines: Vec<String>,
    filepath: String,
    cursor_x: usize,
    cursor_y: usize,
    scroll_offset_y: usize,
    syntax: Syntax,
    show_line_numbers: bool,
    undo_stack: Vec<EditorSnapshot>,
    redo_stack: Vec<EditorSnapshot>,
    prompt: Option<Prompt>,
    last_search: Option<String>,
    status_message: String,
    show_help: bool,
}

impl Editor {
    pub fn new(filepath: String) -> io::Result<Self> {
        let lines = Self::read_lines(&filepath)?;
        let syntax = Self::syntax_for(&filepath);

        Ok(Self {
            lines,
            filepath,
            cursor_x: 0,
            cursor_y: 0,
            scroll_offset_y: 0,
            syntax,
            show_line_numbers: true,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            prompt: None,
            last_search: None,
            status_message: String::from("Ctrl+S save | Ctrl+F find | Ctrl+O open | F1 help | Esc quit"),
            show_help: false,
        })
    }

    fn syntax_for(filepath: &str) -> Syntax {
        if filepath.ends_with(".c") || filepath.ends_with(".h") {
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
            Syntax::CSharp(CSharpSyntax::new().expect("Failed to load C# syntax"))
        } else {
            Syntax::Rust(RustSyntax::new().expect("Failed to load Rust syntax"))
        }
    }

    fn read_lines(filepath: &str) -> io::Result<Vec<String>> {
        match fs::read_to_string(filepath) {
            Ok(content) if content.is_empty() => Ok(vec![String::new()]),
            Ok(content) => Ok(content.lines().map(str::to_string).collect()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(vec![String::new()]),
            Err(error) => Err(error),
        }
    }

    fn snapshot(&self) -> EditorSnapshot {
        EditorSnapshot {
            lines: self.lines.clone(),
            cursor_x: self.cursor_x,
            cursor_y: self.cursor_y,
        }
    }

    fn record_edit(&mut self) {
        self.undo_stack.push(self.snapshot());
        self.redo_stack.clear();
    }

    fn undo(&mut self) {
        if let Some(snapshot) = self.undo_stack.pop() {
            self.redo_stack.push(self.snapshot());
            self.restore(snapshot);
            self.status_message = String::from("Undid last change");
        } else {
            self.status_message = String::from("Nothing to undo");
        }
    }

    fn redo(&mut self) {
        if let Some(snapshot) = self.redo_stack.pop() {
            self.undo_stack.push(self.snapshot());
            self.restore(snapshot);
            self.status_message = String::from("Redid last change");
        } else {
            self.status_message = String::from("Nothing to redo");
        }
    }

    fn restore(&mut self, snapshot: EditorSnapshot) {
        self.lines = snapshot.lines;
        self.cursor_x = snapshot.cursor_x;
        self.cursor_y = snapshot.cursor_y;
        self.ensure_cursor_visible();
    }

    fn open_file(&mut self, filepath: String) -> io::Result<()> {
        let lines = Self::read_lines(&filepath)?;
        self.save_file()?;

        self.lines = lines;
        self.filepath = filepath;
        self.cursor_x = 0;
        self.cursor_y = 0;
        self.scroll_offset_y = 0;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.syntax = Self::syntax_for(&self.filepath);
        self.status_message = format!("Opened {}", self.filepath);
        Ok(())
    }

    fn reset_status_message(&mut self) {
        self.status_message = String::from("Ctrl+S save | Ctrl+F find | Ctrl+O open | F1 help | Esc quit");
    }

    // Save buffer to file
    pub fn save_file(&self) -> std::io::Result<()> {
        let content = self.lines.join("\n");
        fs::write(&self.filepath, &content)
    }

    fn get_visible_lines(&self) -> usize {
        let (_, terminal_height) =
            crossterm::terminal::size().unwrap_or((80, 24));

        (terminal_height as usize).saturating_sub(4).max(1)
    }

    fn ensure_cursor_visible(&mut self) {
        if self.cursor_y >= self.scroll_offset_y + self.get_visible_lines() {
            self.scroll_offset_y = self.cursor_y - self.get_visible_lines() + 1;
        }

        if self.cursor_y < self.scroll_offset_y {
            self.scroll_offset_y = self.cursor_y;
        }
    }

    fn get_screen_row(&self, line_index: usize) -> u16 {
        let relative = line_index.saturating_sub(self.scroll_offset_y);
        3u16.saturating_add(relative as u16)
    }

    fn get_column_offset(&self, _line_index: usize) -> u16 {
        if self.show_line_numbers {
            (self.lines.len().to_string().len() + 2) as u16
        } else {
            2
        }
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
                            io::stdout().execute(Print(text.magenta().bold()))?;
                        }

                        RustToken::Operator(text) => {
                            io::stdout().execute(Print(text.yellow()))?;
                        }

                        RustToken::Comment(text) => {
                            io::stdout().execute(Print(text.green().dim()))?;
                        }

                        RustToken::String(text) => {
                            io::stdout().execute(Print(text.red()))?;
                        }

                        RustToken::Text(text) => {
                            io::stdout().execute(Print(text))?;
                        }

                        RustToken::Macro(text) => {
                            io::stdout().execute(Print(text.magenta().bold()))?;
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
                            io::stdout().execute(Print(text.magenta().bold()))?;
                        }

                        CToken::Preprocessor(text) => {
                            io::stdout().execute(Print(text.magenta().bold()))?;
                        }

                        CToken::Operator(text) => {
                            io::stdout().execute(Print(text.yellow()))?;
                        }

                        CToken::Comment(text) => {
                            io::stdout().execute(Print(text.green().dim()))?;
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
                            io::stdout().execute(Print(text.magenta().bold()))?;
                        }

                        CPPToken::Preprocessor(text) => {
                            io::stdout().execute(Print(text.magenta().bold()))?;
                        }

                        CPPToken::Operator(text) => {
                            io::stdout().execute(Print(text.yellow()))?;
                        }

                        CPPToken::Comment(text) => {
                            io::stdout().execute(Print(text.green().dim()))?;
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
                            io::stdout().execute(Print(text.magenta().bold()))?;
                        }

                        CSharpToken::Preprocessor(text) => {
                            io::stdout().execute(Print(text.magenta().bold()))?;
                        }

                        CSharpToken::Operator(text) => {
                            io::stdout().execute(Print(text.yellow()))?;
                        }

                        CSharpToken::Comment(text) => {
                            io::stdout().execute(Print(text.green().dim()))?;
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
        let (terminal_width, _) = crossterm::terminal::size()?;
        let terminal_width = terminal_width as usize;

        stdout.execute(Clear(ClearType::All))?;

        if self.show_help {
            stdout.execute(MoveTo(0, 0))?;
            stdout.execute(Print(
                format!(
                    "{:width$}",
                    "  NANOVIM | KEYBOARD HELP",
                    width = terminal_width
                )
                .on_blue()
                .white()
                .bold(),
            ))?;
            stdout.execute(MoveTo(0, 2))?;
            stdout.execute(Print("  Arrow keys  Move the cursor"))?;
            stdout.execute(MoveTo(0, 3))?;
            stdout.execute(Print("  Type        Insert text"))?;
            stdout.execute(MoveTo(0, 4))?;
            stdout.execute(Print("  Enter       Start a new line"))?;
            stdout.execute(MoveTo(0, 5))?;
            stdout.execute(Print("  Backspace   Delete before the cursor"))?;
            stdout.execute(MoveTo(0, 6))?;
            stdout.execute(Print("  Ctrl+S      Save the current file"))?;
            stdout.execute(MoveTo(0, 7))?;
            stdout.execute(Print("  Ctrl+Z/Y    Undo / redo"))?;
            stdout.execute(MoveTo(0, 8))?;
            stdout.execute(Print("  Ctrl+F      Search; Enter to find, Esc to cancel"))?;
            stdout.execute(MoveTo(0, 9))?;
            stdout.execute(Print("  F3          Find the next match"))?;
            stdout.execute(MoveTo(0, 10))?;
            stdout.execute(Print("  Ctrl+O      Open another file"))?;
            stdout.execute(MoveTo(0, 11))?;
            stdout.execute(Print("  Ctrl+L      Toggle line numbers"))?;
            stdout.execute(MoveTo(0, 12))?;
            stdout.execute(Print("  F1 / Esc    Close help"))?;
            stdout.execute(MoveTo(0, 14))?;
            stdout.execute(Print("  Press any key to return to the editor".dark_grey()))?;
            return Ok(());
        }

        // Header
        stdout.execute(MoveTo(0, 0))?;
        let title = format!("  NANOVIM  |  {}", self.filepath);
        let title: String = title.chars().take(terminal_width).collect();
        stdout.execute(Print(
            format!("{:<width$}", title, width = terminal_width)
                .on_blue()
                .white()
                .bold(),
        ))?;

        stdout.execute(MoveTo(0, 1))?;
        stdout.execute(Print(
            format!(
                "  {} lines  |  View {}-{}  |  Line numbers: {}",
                self.lines.len(),
                self.scroll_offset_y + 1,
                std::cmp::min(
                    self.scroll_offset_y + self.get_visible_lines(),
                    self.lines.len()
                ),
                if self.show_line_numbers { "on" } else { "off" }
            )
            .dark_grey(),
        ))?;

        stdout.execute(MoveTo(0, 2))?;
        stdout.execute(Print(
            format!("{:-<width$}", "", width = terminal_width).with(Color::DarkGrey),
        ))?;

        // Visible lines
        let start = self.scroll_offset_y;
        let end = std::cmp::min(start + self.get_visible_lines(), self.lines.len());

        for line_index in start..end {
            let screen_row = self.get_screen_row(line_index);

            stdout.execute(MoveTo(0, screen_row))?;

            // Line number
            if self.show_line_numbers {
                let marker = if line_index == self.cursor_y {
                    ">"
                } else {
                    " "
                };
                let gutter = format!(
                    "{}{:>width$} ",
                    marker,
                    line_index + 1,
                    width = self.lines.len().to_string().len(),
                );
                if line_index == self.cursor_y {
                    stdout.execute(Print(gutter.cyan().bold()))?;
                } else {
                    stdout.execute(Print(gutter.dark_grey()))?;
                }
            } else if line_index == self.cursor_y {
                stdout.execute(Print("> ".cyan().bold()))?;
            } else {
                stdout.execute(Print("  ".dark_grey()))?;
            }

            // Syntax-highlighted line
            self.render_line(&self.lines[line_index])?;
        }


        let status_row = crossterm::terminal::size()?.1.saturating_sub(1);
        stdout.execute(MoveTo(0, status_row))?;
        stdout.execute(Clear(ClearType::CurrentLine))?;
        if let Some(prompt) = &self.prompt {
            let (label, value) = match prompt {
                Prompt::Search(value) => ("Search: ", value),
                Prompt::OpenFile(value) => ("Open file: ", value),
            };
            let prompt_text = format!(" {}{} ", label, value);
            stdout.execute(Print(
                format!("{:<width$}", prompt_text, width = terminal_width)
                    .on(Color::DarkBlue)
                    .white(),
            ))?;
            stdout.execute(MoveTo(
                (1 + label.len() + value.chars().count()) as u16,
                status_row,
            ))?;
        } else {
            let position = format!(" Ln {}  Col {} ", self.cursor_y + 1, self.cursor_x + 1);
            let status_width = terminal_width.saturating_sub(position.chars().count());
            let status: String = self.status_message.chars().take(status_width).collect();
            let status_bar = format!(
                "{:<status_width$}{:>position_width$}",
                status,
                position,
                status_width = status_width,
                position_width = position.chars().count()
            );
            stdout.execute(Print(status_bar.on(Color::DarkBlue).white()))?;
        }

        // Put cursor at the correct position.
        // Keep the cursor inside the prompt when a prompt is active.
        if self.prompt.is_none() {
            let cursor_screen_row = self.get_screen_row(self.cursor_y);

            let cursor_column = self.get_column_offset(self.cursor_y)
                + self.lines[self.cursor_y]
                    .chars()
                    .take(self.cursor_x)
                    .map(char::len_utf16)
                    .sum::<usize>() as u16;

            stdout.execute(MoveTo(cursor_column, cursor_screen_row))?;
        }
        stdout.execute(ResetColor)?;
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
        if self.cursor_y < self.lines.len() {
            self.record_edit();
            let line = &mut self.lines[self.cursor_y];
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
            self.record_edit();
            let chars: Vec<char> = current_line.chars().collect();

            let split_index = self.cursor_x.min(chars.len());

            let new_line_before = chars[..split_index].iter().collect();

            let new_line_after = chars[split_index..].iter().collect();

            self.lines[self.cursor_y] = new_line_before;

            self.lines.insert(self.cursor_y + 1, new_line_after);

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

            self.record_edit();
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
        if self.cursor_y < self.lines.len() {
            self.record_edit();
            let line = &mut self.lines[self.cursor_y];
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

    fn find_next(&mut self, query: &str, include_cursor: bool) {
        if query.is_empty() {
            self.status_message = String::from("Search text cannot be empty");
            return;
        }

        let matches: Vec<(usize, usize)> = self
            .lines
            .iter()
            .enumerate()
            .flat_map(|(line_index, line)| {
                line.match_indices(query)
                    .map(move |(byte_index, _)| (line_index, line[..byte_index].chars().count()))
            })
            .collect();

        let found = matches
            .iter()
            .find(|&&(line, column)| {
                line > self.cursor_y
                    || (line == self.cursor_y
                        && if include_cursor {
                            column >= self.cursor_x
                        } else {
                            column > self.cursor_x
                        })
            })
            .or_else(|| matches.first());

        if let Some(&(line, column)) = found {
            self.cursor_y = line;
            self.cursor_x = column;
            self.ensure_cursor_visible();
            self.status_message = format!("Found: {}", query);
        } else {
            self.status_message = format!("Not found: {}", query);
        }
    }

    fn start_prompt(&mut self, prompt: Prompt) {
        self.prompt = Some(prompt);
        self.status_message.clear();
    }

    fn handle_prompt_key(&mut self, key: KeyCode, ctrl_pressed: bool) {
        if ctrl_pressed {
            return;
        }

        match key {
            KeyCode::Esc => {
                self.prompt = None;
                self.status_message = String::from("Cancelled");
            }
            KeyCode::Backspace => match self.prompt.as_mut() {
                Some(Prompt::Search(value)) | Some(Prompt::OpenFile(value)) => {
                    value.pop();
                }
                None => {}
            },
            KeyCode::Enter => {
                let prompt = self.prompt.take();
                match prompt {
                    Some(Prompt::Search(query)) => {
                        self.last_search = Some(query.clone());
                        self.find_next(&query, true);
                    }
                    Some(Prompt::OpenFile(filepath)) if !filepath.trim().is_empty() => {
                        match self.open_file(filepath.trim().to_string()) {
                            Ok(()) => {}
                            Err(error) => {
                                self.status_message = format!("Could not open file: {}", error);
                            }
                        }
                    }
                    Some(Prompt::OpenFile(_)) => {
                        self.status_message = String::from("Enter a file path to open");
                    }
                    None => {}
                }
            }
            KeyCode::Char(character) => match self.prompt.as_mut() {
                Some(Prompt::Search(value)) | Some(Prompt::OpenFile(value)) => {
                    value.push(character);
                }
                None => {}
            },
            _ => {}
        }
    }

    pub fn handle_input(&self) -> std::io::Result<Option<(KeyCode, bool)>> {
        if poll(std::time::Duration::from_millis(100))? {
            match read()? {
                Event::Key(key_event) => Ok(Some((
                    key_event.code,
                    key_event.modifiers.contains(KeyModifiers::CONTROL),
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
                if self.show_help {
                    self.show_help = false;
                } else if self.prompt.is_some() {
                    self.handle_prompt_key(key, ctrl_pressed);
                } else {
                    match key {
                        KeyCode::Esc => break,
                        KeyCode::F(1) => self.show_help = true,
                        KeyCode::F(3) => {
                            if let Some(query) = self.last_search.clone() {
                                self.find_next(&query, false);
                            } else {
                                self.status_message = String::from("Use Ctrl+F to start a search");
                            }
                        }
                        KeyCode::Up => self.move_up(),
                        KeyCode::Down => self.move_down(),
                        KeyCode::Left => self.move_left(),
                        KeyCode::Right => self.move_right(),
                        KeyCode::Enter => self.insert_newline(),
                        KeyCode::Backspace => self.delete_backward(),
                        KeyCode::Char('s') if ctrl_pressed => {
                            self.save_file()?;
                            self.status_message = format!("Saved {}", self.filepath);
                        }
                        KeyCode::Char('z') if ctrl_pressed => self.undo(),
                        KeyCode::Char('y') if ctrl_pressed => self.redo(),
                        KeyCode::Char('f') if ctrl_pressed => {
                            self.start_prompt(Prompt::Search(String::new()));
                        }
                        KeyCode::Char('o') if ctrl_pressed => {
                            self.start_prompt(Prompt::OpenFile(String::new()));
                        }
                        KeyCode::Char('l') if ctrl_pressed => {
                            self.show_line_numbers = !self.show_line_numbers;
                            self.status_message = format!(
                                "Line numbers {}",
                                if self.show_line_numbers { "on" } else { "off" }
                            );
                        }
                        KeyCode::Char(c) => self.insert_char(c),
                        _ => {}
                    }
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
    let filepath = if let Some(filepath) = std::env::args().nth(1) {
        filepath
    } else {
        println!("==================================");
        println!("          Nanovim Editor          ");
        println!("==================================");
        println!("Enter the file path to open or create:");

        let mut filepath = String::new();
        io::stdin().read_line(&mut filepath)?;
        filepath.trim().to_string()
    };

    let mut editor = Editor::new(filepath)?;

    editor.run()?;

    // Save before exiting
    editor.save_file()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Editor;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_path(name: &str) -> String {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX epoch")
            .as_nanos();
        std::env::temp_dir()
            .join(format!(
                "nanovim-{}-{}-{}",
                name,
                std::process::id(),
                unique
            ))
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn undo_and_redo_restore_text() {
        let mut editor = Editor::new(temporary_path("history")).unwrap();
        editor.insert_char('a');
        editor.insert_char('b');

        editor.undo();
        assert_eq!(editor.lines, vec!["a"]);
        editor.redo();
        assert_eq!(editor.lines, vec!["ab"]);

        editor.undo();
        editor.insert_char('c');
        editor.redo();
        assert_eq!(editor.lines, vec!["ac"]);
    }

    #[test]
    fn search_finds_unicode_and_wraps() {
        let mut editor = Editor::new(temporary_path("search")).unwrap();
        editor.lines = vec!["hello 世界".to_string(), "hello again".to_string()];

        editor.find_next("世", true);
        assert_eq!((editor.cursor_y, editor.cursor_x), (0, 6));
        editor.find_next("hello", false);
        assert_eq!((editor.cursor_y, editor.cursor_x), (1, 0));
        editor.find_next("hello", false);
        assert_eq!((editor.cursor_y, editor.cursor_x), (0, 0));
    }

    #[test]
    fn opening_another_file_saves_current_buffer() {
        let current_path = temporary_path("current.txt");
        let next_path = temporary_path("next.txt");
        fs::write(&current_path, "first").unwrap();
        fs::write(&next_path, "second").unwrap();

        let mut editor = Editor::new(current_path.clone()).unwrap();
        editor.insert_char('!');
        editor.open_file(next_path.clone()).unwrap();

        assert_eq!(fs::read_to_string(&current_path).unwrap(), "!first");
        assert_eq!(editor.lines, vec!["second"]);
        assert_eq!(editor.filepath, next_path);

        fs::remove_file(current_path).unwrap();
        fs::remove_file(next_path).unwrap();
    }
}