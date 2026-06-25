use windows::Win32::System::Console::*;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::core::PCWSTR;
use std::process::Command;
use std::env;
use std::path::PathBuf;

const MAX_INPUT: usize = 8192;
const MAX_HISTORY: usize = 100;
const DEFAULT_WIDTH: i16 = 120;
const DEFAULT_HEIGHT: i16 = 30;
const BUFFER_HEIGHT: i16 = 9000;

struct ConsoleState {
    input_buffer: Vec<u16>,
    cursor_pos: usize,
    history: Vec<String>,
    history_index: usize,
    running: bool,
    h_stdin: HANDLE,
    h_stdout: HANDLE,
    original_mode: CONSOLE_MODE,
    original_output_mode: CONSOLE_MODE,
    current_directory: PathBuf,
    console_width: i16,
    console_height: i16,
    current_color: u16,
    original_font: CONSOLE_FONT_INFOEX,
    fullscreen_state: u8,
    transparency_state: u8,
}

#[cfg(windows)]
fn get_clipboard_text() -> Result<String, String> {
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return Err("Failed to open clipboard".to_string());
        }
        
        let handle = GetClipboardData(13); // CF_UNICODETEXT = 13
        if handle == 0 {
            CloseClipboard();
            return Err("No text in clipboard".to_string());
        }
        
        let ptr = GlobalLock(handle) as *const u16;
        if ptr.is_null() {
            CloseClipboard();
            return Err("Failed to lock clipboard".to_string());
        }
        
        let mut len = 0;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        
        let slice = std::slice::from_raw_parts(ptr, len);
        let text = String::from_utf16_lossy(slice);
        
        GlobalUnlock(handle);
        CloseClipboard();
        
        Ok(text)
    }
}

#[cfg(windows)]
fn set_clipboard_text(text: &str) -> Result<(), String> {
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return Err("Failed to open clipboard".to_string());
        }
        
        EmptyClipboard();
        
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let size = (wide.len() * 2) as usize;
        
        let handle = GlobalAlloc(GMEM_MOVEABLE, size);
        if handle == 0 {
            CloseClipboard();
            return Err("Failed to allocate memory".to_string());
        }
        
        let ptr = GlobalLock(handle);
        if ptr == 0 {
            GlobalFree(handle);
            CloseClipboard();
            return Err("Failed to lock memory".to_string());
        }
        
        std::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, ptr as *mut u8, size);
        GlobalUnlock(handle);
        
        if SetClipboardData(13, handle) == 0 {
            GlobalFree(handle);
            CloseClipboard();
            return Err("Failed to set clipboard data".to_string());
        }
        
        CloseClipboard();
        Ok(())
    }
}

impl ConsoleState {
    fn new() -> Result<Self, String> {
        unsafe {
            let _ = AllocConsole();
            
            let h_stdin = GetStdHandle(STD_INPUT_HANDLE)
                .map_err(|e| format!("Failed to get stdin handle: {:?}", e))?;
            let h_stdout = GetStdHandle(STD_OUTPUT_HANDLE)
                .map_err(|e| format!("Failed to get stdout handle: {:?}", e))?;
            
            let mut console_info = CONSOLE_SCREEN_BUFFER_INFO::default();
            GetConsoleScreenBufferInfo(h_stdout, &mut console_info)
                .map_err(|e| format!("Failed to get console info: {:?}", e))?;
            
            let console_width = console_info.dwSize.X;
            let console_height = console_info.srWindow.Bottom - console_info.srWindow.Top + 1;
            
            let mut original_font = CONSOLE_FONT_INFOEX::default();
            original_font.cbSize = std::mem::size_of::<CONSOLE_FONT_INFOEX>() as u32;
            GetCurrentConsoleFontEx(h_stdout, false, &mut original_font).ok();
            
            let mut new_font = CONSOLE_FONT_INFOEX::default();
            new_font.cbSize = std::mem::size_of::<CONSOLE_FONT_INFOEX>() as u32;
            new_font.nFont = 0;
            new_font.dwFontSize = COORD { X: 7, Y: 14 };
            new_font.FontFamily = 54;
            new_font.FontWeight = 400;
            
            let face_name: Vec<u16> = "Consolas\0".encode_utf16().collect();
            for (i, &ch) in face_name.iter().enumerate() {
                if i < 32 {
                    new_font.FaceName[i] = ch;
                }
            }
            
            SetCurrentConsoleFontEx(h_stdout, false, &new_font).ok();
            
            let buffer_size = COORD { X: DEFAULT_WIDTH, Y: BUFFER_HEIGHT };
            SetConsoleScreenBufferSize(h_stdout, buffer_size).ok();
            
            let window_rect = SMALL_RECT {
                Left: 0,
                Top: 0,
                Right: DEFAULT_WIDTH - 1,
                Bottom: DEFAULT_HEIGHT - 1,
            };
            SetConsoleWindowInfo(h_stdout, true, &window_rect).ok();
            
            let mut console_mode: CONSOLE_MODE = Default::default();
            GetConsoleMode(h_stdin, &mut console_mode).ok();
            let mode = console_mode | ENABLE_EXTENDED_FLAGS | ENABLE_QUICK_EDIT_MODE | ENABLE_INSERT_MODE;
            SetConsoleMode(h_stdin, mode).ok();
            
            let mut original_mode = CONSOLE_MODE::default();
            GetConsoleMode(h_stdin, &mut original_mode)
                .map_err(|e| format!("Failed to get console mode: {:?}", e))?;
            
            let mut original_output_mode = CONSOLE_MODE::default();
            GetConsoleMode(h_stdout, &mut original_output_mode).ok();
            
            let new_mode = original_mode & !(ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT | ENABLE_PROCESSED_INPUT) 
                | ENABLE_WRAP_AT_EOL_OUTPUT | ENABLE_EXTENDED_FLAGS | ENABLE_QUICK_EDIT_MODE | ENABLE_INSERT_MODE;
            SetConsoleMode(h_stdin, new_mode)
                .map_err(|e| format!("Failed to set console mode: {:?}", e))?;
            
            let _ = SetConsoleMode(h_stdout, original_output_mode | ENABLE_WRAP_AT_EOL_OUTPUT | ENABLE_PROCESSED_OUTPUT);
            
            let white_bg: u16 = 0xF0;
            let _ = SetConsoleTextAttribute(h_stdout, CONSOLE_CHARACTER_ATTRIBUTES(white_bg));
            
            let console_window = GetConsoleWindow();
            if console_window != 0 {
                SetWindowLongW(console_window, GWL_EXSTYLE, 
                    GetWindowLongW(console_window, GWL_EXSTYLE) | WS_EX_LAYERED as i32);
                SetLayeredWindowAttributes(console_window, 0, 255, LWA_ALPHA);
            }
            
            let current_directory = env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("C:\\"));
            
            Ok(ConsoleState {
                input_buffer: Vec::with_capacity(MAX_INPUT),
                cursor_pos: 0,
                history: Vec::new(),
                history_index: 0,
                running: true,
                h_stdin,
                h_stdout,
                original_mode,
                original_output_mode,
                current_directory,
                console_width,
                console_height,
                current_color: white_bg,
                original_font,
                fullscreen_state: 0,
                transparency_state: 0,
            })
        }
    }
    
    fn restore(&self) {
        unsafe {
            let _ = SetConsoleMode(self.h_stdin, self.original_mode);
            let _ = SetConsoleMode(self.h_stdout, self.original_output_mode);
            let _ = SetCurrentConsoleFontEx(self.h_stdout, false, &self.original_font);
            
            let console_window = GetConsoleWindow();
            if console_window != 0 {
                SetLayeredWindowAttributes(console_window, 0, 255, LWA_ALPHA);
            }
        }
    }
    
    fn normalize_path(path: &PathBuf) -> String {
        let path_str = path.display().to_string();
        path_str
            .trim_start_matches("\\\\?\\")
            .trim_start_matches("\\\\.\\")
            .to_string()
    }
    
    unsafe fn cycle_transparency(&mut self) {
        let console_window = GetConsoleWindow();
        if console_window == 0 {
            return;
        }
        
        self.transparency_state = (self.transparency_state + 1) % 3;
        
        let alpha = match self.transparency_state {
            0 => 255,
            1 => 179,
            2 => 77,
            _ => 255,
        };
        
        let ex_style = GetWindowLongW(console_window, GWL_EXSTYLE);
        SetWindowLongW(console_window, GWL_EXSTYLE, ex_style | WS_EX_LAYERED as i32);
        SetLayeredWindowAttributes(console_window, 0, alpha as u8, LWA_ALPHA);
        
        let percent = match self.transparency_state {
            0 => "100%",
            1 => "70%",
            2 => "30%",
            _ => "100%",
        };
        
        self.write_console(&format!("\r\nПрозрачность: {}\r\n", percent));
        self.redraw_input();
    }
    
    unsafe fn update_console_dimensions(&mut self) {
        let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
        if GetConsoleScreenBufferInfo(self.h_stdout, &mut info).is_ok() {
            self.console_width = info.dwSize.X;
            self.console_height = info.srWindow.Bottom - info.srWindow.Top + 1;
        }
    }
    
    unsafe fn toggle_fullscreen(&mut self) {
        let console_window = GetConsoleWindow();
        if console_window == 0 {
            return;
        }
        
        self.fullscreen_state = (self.fullscreen_state + 1) % 3;
        
        match self.fullscreen_state {
            0 => {
                let style = GetWindowLongW(console_window, GWL_STYLE);
                SetWindowLongW(console_window, GWL_STYLE, style | WS_OVERLAPPEDWINDOW as i32);
                
                SetWindowPos(console_window, 0, 100, 100, 800, 600, SWP_FRAMECHANGED | SWP_SHOWWINDOW);
                
                let buffer_size = COORD { X: DEFAULT_WIDTH, Y: BUFFER_HEIGHT };
                SetConsoleScreenBufferSize(self.h_stdout, buffer_size).ok();
                
                let window_rect = SMALL_RECT {
                    Left: 0, Top: 0,
                    Right: DEFAULT_WIDTH - 1,
                    Bottom: DEFAULT_HEIGHT - 1,
                };
                SetConsoleWindowInfo(self.h_stdout, true, &window_rect).ok();
            }
            1 => {
                ShowWindow(console_window, SW_MAXIMIZE);
            }
            2 => {
                let style = GetWindowLongW(console_window, GWL_STYLE);
                SetWindowLongW(console_window, GWL_STYLE, (style & !WS_OVERLAPPEDWINDOW as i32) | WS_POPUP as i32);
                
                let screen_width = GetSystemMetrics(SM_CXSCREEN);
                let screen_height = GetSystemMetrics(SM_CYSCREEN);
                
                SetWindowPos(console_window, 0, 0, 0, screen_width, screen_height, SWP_FRAMECHANGED | SWP_SHOWWINDOW);
                
                let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
                if GetConsoleScreenBufferInfo(self.h_stdout, &mut info).is_ok() {
                    let font_width = info.dwMaximumWindowSize.X as i32;
                    if font_width > 0 {
                        let new_width = (screen_width / font_width) as i16;
                        let new_size = COORD { X: new_width.max(80), Y: BUFFER_HEIGHT };
                        SetConsoleScreenBufferSize(self.h_stdout, new_size).ok();
                        
                        let font_height = if info.dwSize.Y > 0 {
                            info.dwSize.Y as i32 / (info.srWindow.Bottom - info.srWindow.Top + 1).max(1) as i32
                        } else { 1 };
                        
                        let window_height = if font_height > 0 {
                            (screen_height / font_height) as i16
                        } else { 30 };
                        
                        let new_window = SMALL_RECT {
                            Left: 0, Top: 0,
                            Right: new_width.max(80) - 1,
                            Bottom: window_height.min(BUFFER_HEIGHT - 1).max(24),
                        };
                        SetConsoleWindowInfo(self.h_stdout, true, &new_window).ok();
                    }
                }
            }
            _ => {}
        }
        
        self.update_console_dimensions();
    }
    
    unsafe fn write_console(&self, text: &str) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        if wide.is_empty() { return; }
        let mut written = 0u32;
        let _ = WriteConsoleW(self.h_stdout, &wide, Some(&mut written), None);
    }
    
    fn get_prompt(&self) -> String {
        format!("{}>", Self::normalize_path(&self.current_directory))
    }
    
    unsafe fn print_prompt(&self) {
        self.write_console(&self.get_prompt());
    }
    
    unsafe fn get_cursor_position(&self) -> Result<(i16, i16), String> {
        let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
        GetConsoleScreenBufferInfo(self.h_stdout, &mut info)
            .map_err(|e| format!("Failed to get cursor position: {:?}", e))?;
        Ok((info.dwCursorPosition.X, info.dwCursorPosition.Y))
    }
    
    unsafe fn set_cursor_position(&self, x: i16, y: i16) {
        let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
        if GetConsoleScreenBufferInfo(self.h_stdout, &mut info).is_ok() {
            let x = x.max(0).min(info.dwSize.X - 1);
            let y = y.max(0).min(info.dwSize.Y - 1);
            let _ = SetConsoleCursorPosition(self.h_stdout, COORD { X: x, Y: y });
        }
    }
    
    unsafe fn clear_screen(&self) {
        let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
        if GetConsoleScreenBufferInfo(self.h_stdout, &mut info).is_err() { return; }
        
        let size = info.dwSize.X as u32 * info.dwSize.Y as u32;
        let mut written = 0u32;
        
        let _ = FillConsoleOutputCharacterW(self.h_stdout, ' ' as u16, size, COORD { X: 0, Y: 0 }, &mut written);
        let _ = FillConsoleOutputAttribute(self.h_stdout, self.current_color, size, COORD { X: 0, Y: 0 }, &mut written);
        
        self.set_cursor_position(0, 0);
    }
    
    unsafe fn redraw_input(&self) {
        let prompt_len = self.get_prompt().encode_utf16().count() as i16;
        let total_len = prompt_len + self.input_buffer.len() as i16;
        let total_lines = if total_len == 0 { 1 } else { (total_len + self.console_width - 1) / self.console_width };
        
        let (_, current_y) = self.get_cursor_position().unwrap_or((0, 0));
        let start_y = current_y - (total_lines - 1);
        
        for i in 0..total_lines {
            let y = start_y + i;
            if y >= 0 {
                let mut written = 0u32;
                let _ = FillConsoleOutputCharacterW(self.h_stdout, ' ' as u16, self.console_width as u32, COORD { X: 0, Y: y }, &mut written);
                let _ = FillConsoleOutputAttribute(self.h_stdout, self.current_color, self.console_width as u32, COORD { X: 0, Y: y }, &mut written);
            }
        }
        
        self.set_cursor_position(0, start_y);
        self.print_prompt();
        
        if !self.input_buffer.is_empty() {
            let mut written = 0u32;
            let _ = WriteConsoleW(self.h_stdout, &self.input_buffer, Some(&mut written), None);
        }
        
        let cursor_total = prompt_len + self.cursor_pos as i16;
        let cursor_line = cursor_total / self.console_width;
        let cursor_col = cursor_total % self.console_width;
        
        self.set_cursor_position(cursor_col, start_y + cursor_line);
    }
    
    unsafe fn handle_char(&mut self, ch: u16) {
        if self.input_buffer.len() < MAX_INPUT {
            self.input_buffer.insert(self.cursor_pos, ch);
            self.cursor_pos += 1;
            self.redraw_input();
        }
    }
    
    unsafe fn handle_backspace(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
            self.input_buffer.remove(self.cursor_pos);
            self.redraw_input();
        }
    }
    
    unsafe fn handle_delete(&mut self) {
        if self.cursor_pos < self.input_buffer.len() {
            self.input_buffer.remove(self.cursor_pos);
            self.redraw_input();
        }
    }
    
    unsafe fn handle_left(&mut self) { if self.cursor_pos > 0 { self.cursor_pos -= 1; self.redraw_input(); } }
    unsafe fn handle_right(&mut self) { if self.cursor_pos < self.input_buffer.len() { self.cursor_pos += 1; self.redraw_input(); } }
    
    unsafe fn handle_up(&mut self) {
        if !self.history.is_empty() && self.history_index > 0 {
            self.history_index -= 1;
            if let Some(cmd) = self.history.get(self.history_index) {
                self.input_buffer = cmd.encode_utf16().collect();
                self.cursor_pos = self.input_buffer.len();
                self.redraw_input();
            }
        }
    }
    
    unsafe fn handle_down(&mut self) {
        if self.history_index < self.history.len() {
            self.history_index += 1;
            if self.history_index < self.history.len() {
                if let Some(cmd) = self.history.get(self.history_index) {
                    self.input_buffer = cmd.encode_utf16().collect();
                    self.cursor_pos = self.input_buffer.len();
                    self.redraw_input();
                }
            } else {
                self.input_buffer.clear();
                self.cursor_pos = 0;
                self.redraw_input();
            }
        }
    }
    
    unsafe fn handle_home(&mut self) { self.cursor_pos = 0; self.redraw_input(); }
    unsafe fn handle_end(&mut self) { self.cursor_pos = self.input_buffer.len(); self.redraw_input(); }
    
    fn handle_enter(&mut self) {
        unsafe { self.write_console("\r\n"); }
        
        if !self.input_buffer.is_empty() {
            let cmd = String::from_utf16_lossy(&self.input_buffer);
            let cmd = cmd.trim().to_string();
            
            if !cmd.is_empty() {
                self.history.push(cmd.clone());
                if self.history.len() > MAX_HISTORY { self.history.remove(0); }
                self.history_index = self.history.len();
                self.process_command(&cmd);
            }
        }
        
        self.input_buffer.clear();
        self.cursor_pos = 0;
        unsafe { self.print_prompt(); }
    }
    
    fn process_command(&mut self, cmd: &str) {
        let cmd = cmd.trim();
        if cmd.is_empty() { return; }
        if !self.execute_internal_command(cmd) {
            self.execute_external_command(cmd);
        }
    }
    
    fn set_color(&mut self, color: u16) {
        let bg = (color >> 4) & 0x0F;
        let fg = color & 0x0F;
        let final_color = if bg == fg { 0x0F } else { color };
        self.current_color = final_color;
        unsafe { let _ = SetConsoleTextAttribute(self.h_stdout, CONSOLE_CHARACTER_ATTRIBUTES(final_color)); }
    }
    
    fn invert_color(&self) -> u16 {
        let bg = (self.current_color >> 4) & 0x0F;
        let fg = self.current_color & 0x0F;
        (fg << 4) | bg
    }
    
    fn execute_internal_command(&mut self, cmd: &str) -> bool {
        let cmd_lower = cmd.to_lowercase();
        
        if cmd_lower == "exit" || cmd_lower == "quit" { self.running = false; return true; }
        
        if cmd_lower == "help" || cmd_lower == "?" {
            println!();
            println!("Dream Terminal v1.0 - Справка");
            println!("  exit, quit      - Выход");
            println!("  help, ?         - Справка");
            println!("  cls             - Очистить экран");
            println!("  echo <текст>    - Вывести текст");
            println!("  time            - Время");
            println!("  date            - Дата");
            println!("  ver             - Версия");
            println!("  cd <путь>       - Сменить директорию");
            println!("  dir             - Содержимое папки");
            println!("  color <б><т>    - Цвет (0-F)");
            println!("  type <файл>     - Содержимое файла");
            println!();
            println!("Горячие клавиши:");
            println!("  F1 - Справка        F2 - Инвертировать цвет");
            println!("  F11 - Экран         F12 - Прозрачность");
            println!("  Esc - Очистить      Tab - Автодополнение");
            println!("  Ctrl+S - В начало   Ctrl+A - Выделить все");
            println!("  Ctrl+C - Копировать Ctrl+V - Вставить");
            println!("  Ctrl+L - Очистить   Ctrl+D - Выход");
            println!("  Ctrl+K - Удалить до конца  Ctrl+U - Удалить до начала");
            println!("  Ctrl+W - Удалить слово");
            println!("  Alt+F4 - Закрыть");
            println!();
            return true;
        }
        
        if cmd_lower == "cls" { unsafe { self.clear_screen(); self.set_cursor_position(0, 0); } return true; }
        if cmd.to_lowercase().starts_with("echo ") { println!("{}", &cmd[5..]); return true; }
        
        if cmd.to_lowercase().starts_with("color ") {
            let color_str = &cmd[6..];
            if color_str.len() == 2 {
                if let (Ok(bg), Ok(fg)) = (u32::from_str_radix(&color_str[0..1], 16), u32::from_str_radix(&color_str[1..2], 16)) {
                    let attributes = ((bg as u16) << 4) | (fg as u16);
                    self.set_color(attributes);
                    unsafe {
                        let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
                        if GetConsoleScreenBufferInfo(self.h_stdout, &mut info).is_ok() {
                            let size = info.dwSize.X as u32 * info.dwSize.Y as u32;
                            let mut written = 0u32;
                            let _ = FillConsoleOutputAttribute(self.h_stdout, self.current_color, size, COORD { X: 0, Y: 0 }, &mut written);
                        }
                    }
                }
            }
            return true;
        }
        
        if cmd_lower == "time" { println!("{}", chrono::Local::now().format("%H:%M:%S")); return true; }
        if cmd_lower == "date" { println!("{}", chrono::Local::now().format("%d.%m.%Y")); return true; }
        if cmd_lower == "ver" { println!("Dream Terminal v1.0 [Windows 10.0]"); return true; }
        
        if cmd.to_lowercase().starts_with("cd ") || cmd.to_lowercase().starts_with("chdir ") {
            let path = cmd[3..].trim().to_string();
            let new_path = if path == ".." {
                self.current_directory.parent().map(|p| p.to_path_buf()).unwrap_or(self.current_directory.clone())
            } else if path == "\\" || path == "/" {
                PathBuf::from("\\")
            } else {
                let mut p = self.current_directory.clone();
                p.push(&path);
                p
            };
            
            if new_path.exists() && new_path.is_dir() {
                match new_path.canonicalize() {
                    Ok(canonical) => self.current_directory = canonical,
                    Err(_) => self.current_directory = new_path,
                }
                env::set_current_dir(&self.current_directory).ok();
            } else {
                println!("Системе не удается найти указанный путь.");
            }
            return true;
        }
        
        if cmd_lower == "dir" {
            if let Ok(entries) = std::fs::read_dir(&self.current_directory) {
                println!();
                println!(" Содержимое папки {}", Self::normalize_path(&self.current_directory));
                println!();
                for entry in entries {
                    if let Ok(entry) = entry {
                        let name = entry.file_name().to_string_lossy().to_string();
                        if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                            println!("    {:<30}  <DIR>", name);
                        } else {
                            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                            println!("    {:<30}  {:>10} байт", name, size);
                        }
                    }
                }
                println!();
            }
            return true;
        }
        
        if cmd.to_lowercase().starts_with("type ") {
            let filename = &cmd[5..].trim();
            let mut path = self.current_directory.clone();
            path.push(filename);
            match std::fs::read_to_string(&path) {
                Ok(content) => { for line in content.lines() { println!("{}", line); } }
                Err(e) => { println!("Ошибка при чтении файла: {}", e); }
            }
            return true;
        }
        
        false
    }
    
    fn execute_external_command(&self, cmd: &str) {
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        
        if parts.is_empty() { return; }
        
        let program = parts[0].to_lowercase();
        
        let new_window_commands = ["cmd", "powershell", "python", "node", "wsl", "bash"];
        
        let gui_commands = [
            "notepad", "calc", "mspaint", "explorer", "taskmgr",
            "regedit", "control", "mmc", "compmgmt", "devmgmt",
            "diskmgmt", "eventvwr", "perfmon", "services", "taskschd",
            "write", "wordpad", "charmap", "snippingtool", "winver",
        ];
        
        let async_commands = [
            "start", "code", "idea", "devenv", "msbuild",
        ];
        
        if gui_commands.contains(&program.as_str()) {
            let args: Vec<&str> = parts[1..].to_vec();
            let _ = Command::new(&parts[0]).args(&args).spawn();
        } else if new_window_commands.contains(&program.as_str()) || async_commands.contains(&program.as_str()) {
            let args_str = parts[1..].join(" ");
            let _ = Command::new("cmd.exe")
                .args(&["/C", "start", "", parts[0], &args_str])
                .current_dir(&self.current_directory)
                .spawn();
        } else {
            let output = Command::new("cmd.exe")
                .args(&["/C", cmd])
                .current_dir(&self.current_directory)
                .output();
            
            match output {
                Ok(output) => {
                    if !output.stdout.is_empty() {
                        if let Ok(text) = String::from_utf8(output.stdout) { print!("{}", text); }
                    }
                    if !output.stderr.is_empty() {
                        if let Ok(text) = String::from_utf8(output.stderr) { eprint!("{}", text); }
                    }
                }
                Err(_) => {
                    println!("'{}' не является внутренней или внешней", cmd);
                    println!("командой, исполняемой программой или пакетным файлом.");
                }
            }
        }
    }
}

#[link(name = "user32")]
extern "system" {
    fn GetConsoleWindow() -> isize;
    fn GetWindowLongW(hWnd: isize, nIndex: i32) -> i32;
    fn SetWindowLongW(hWnd: isize, nIndex: i32, dwNewLong: i32) -> i32;
    fn SetWindowPos(hWnd: isize, hWndInsertAfter: isize, X: i32, Y: i32, cx: i32, cy: i32, uFlags: u32) -> i32;
    fn GetSystemMetrics(nIndex: i32) -> i32;
    fn ShowWindow(hWnd: isize, nCmdShow: i32) -> i32;
    fn SetLayeredWindowAttributes(hWnd: isize, crKey: u32, bAlpha: u8, dwFlags: u32) -> i32;
    fn OpenClipboard(hWndNewOwner: *mut std::ffi::c_void) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn GetClipboardData(uFormat: u32) -> isize;
    fn SetClipboardData(uFormat: u32, hMem: isize) -> isize;
    fn GlobalAlloc(uFlags: u32, dwBytes: usize) -> isize;
    fn GlobalLock(hMem: isize) -> isize;
    fn GlobalUnlock(hMem: isize) -> i32;
    fn GlobalFree(hMem: isize) -> isize;
}

#[link(name = "kernel32")]
extern "system" {
    fn AllocConsole() -> i32;
}

const GWL_STYLE: i32 = -16;
const GWL_EXSTYLE: i32 = -20;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
const WS_POPUP: u32 = 0x80000000;
const WS_EX_LAYERED: u32 = 0x00080000;
const SWP_FRAMECHANGED: u32 = 0x0020;
const SWP_SHOWWINDOW: u32 = 0x0040;
const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
const SW_MAXIMIZE: i32 = 3;
const LWA_ALPHA: u32 = 0x00000002;
const GMEM_MOVEABLE: u32 = 0x0002;

fn main() {
    unsafe {
        let title: Vec<u16> = "Dream Terminal v1.0\0".encode_utf16().collect();
        let _ = SetConsoleTitleW(PCWSTR::from_raw(title.as_ptr()));
        let _ = SetConsoleCP(65001);
        let _ = SetConsoleOutputCP(65001);
    }
    
    let mut state = match ConsoleState::new() {
        Ok(state) => state,
        Err(e) => { eprintln!("{}", e); return; }
    };
    
    let args: Vec<String> = env::args().collect();
    
    if args.len() > 1 {
        let path_str = args[1].trim_matches('"').trim().to_string();
        
        if !path_str.is_empty() {
            let path = PathBuf::from(&path_str);
            
            let dir_path = if path.is_dir() {
                path
            } else if path.is_file() {
                path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| env::current_dir().unwrap_or(PathBuf::from("C:\\")))
            } else {
                env::current_dir().unwrap_or(PathBuf::from("C:\\"))
            };
            
            if dir_path.exists() {
                match dir_path.canonicalize() {
                    Ok(canonical) => state.current_directory = canonical,
                    Err(_) => state.current_directory = dir_path,
                }
                env::set_current_dir(&state.current_directory).ok();
            }
        }
    }
    
    if args.len() > 2 {
        let cmd_parts: Vec<String> = args[2..].iter()
            .map(|a| a.trim_matches('"').to_string())
            .filter(|a| !a.is_empty())
            .collect();
        
        if !cmd_parts.is_empty() {
            let cmd = cmd_parts.join(" ");
            state.process_command(&cmd);
        }
    }
    
    unsafe {
        state.clear_screen();
        state.set_cursor_position(0, 0);
        state.print_prompt();
    }
    
    let mut input_buffer = [INPUT_RECORD::default(); 1];
    let mut events_read = 0u32;
    
    while state.running {
        unsafe {
            state.update_console_dimensions();
            
            let result = ReadConsoleInputW(state.h_stdin, &mut input_buffer, &mut events_read);
            
            if result.is_err() || events_read == 0 { continue; }
            
            let record = &input_buffer[0];
            
            if record.EventType == MOUSE_EVENT as u16 { continue; }
            if record.EventType != KEY_EVENT as u16 { continue; }
            
            let key = record.Event.KeyEvent;
            if key.bKeyDown == BOOL::from(false) { continue; }
            
            let vk = VIRTUAL_KEY(key.wVirtualKeyCode);
            let ch = key.uChar.UnicodeChar;
            let ctrl_pressed = (key.dwControlKeyState & (LEFT_CTRL_PRESSED | RIGHT_CTRL_PRESSED)) != 0;
            
            if vk == VK_F4 && (key.dwControlKeyState & (LEFT_ALT_PRESSED | RIGHT_ALT_PRESSED)) != 0 {
                state.running = false;
                continue;
            }
            
            if ctrl_pressed {
                match vk {
                    VK_S => {
                        state.cursor_pos = 0;
                        state.redraw_input();
                    }
                    VK_A => {
                        if !state.input_buffer.is_empty() {
                            let text = String::from_utf16_lossy(&state.input_buffer);
                            if set_clipboard_text(&text).is_ok() {
                                state.write_console("\r\n[Выделено и скопировано]\r\n");
                            }
                        }
                        state.redraw_input();
                    }
                    VK_C => {
                        if state.input_buffer.is_empty() {
                            state.write_console("^C\r\n");
                            state.input_buffer.clear();
                            state.cursor_pos = 0;
                            state.print_prompt();
                        } else {
                            let text = String::from_utf16_lossy(&state.input_buffer);
                            set_clipboard_text(&text).ok();
                        }
                    }
                    VK_V => {
                        if let Ok(clipboard) = get_clipboard_text() {
                            for ch in clipboard.encode_utf16() {
                                if ch != 0x0A && ch != 0x0D {
                                    state.handle_char(ch);
                                }
                            }
                        }
                    }
                    VK_L => {
                        state.clear_screen();
                        state.input_buffer.clear();
                        state.cursor_pos = 0;
                        state.set_cursor_position(0, 0);
                        state.print_prompt();
                    }
                    VK_D => {
                        if state.input_buffer.is_empty() {
                            state.running = false;
                        } else {
                            state.handle_delete();
                        }
                    }
                    VK_K => {
                        if state.cursor_pos < state.input_buffer.len() {
                            state.input_buffer.truncate(state.cursor_pos);
                            state.redraw_input();
                        }
                    }
                    VK_U => {
                        if state.cursor_pos > 0 {
                            let remaining = state.input_buffer[state.cursor_pos..].to_vec();
                            state.input_buffer = remaining;
                            state.cursor_pos = 0;
                            state.redraw_input();
                        }
                    }
                    VK_W => {
                        if state.cursor_pos > 0 {
                            let mut pos = state.cursor_pos;
                            while pos > 0 && state.input_buffer[pos - 1] == ' ' as u16 {
                                pos -= 1;
                            }
                            while pos > 0 && state.input_buffer[pos - 1] != ' ' as u16 {
                                pos -= 1;
                            }
                            let removed = state.cursor_pos - pos;
                            for _ in 0..removed {
                                state.input_buffer.remove(pos);
                            }
                            state.cursor_pos = pos;
                            state.redraw_input();
                        }
                    }
                    VK_LEFT => {
                        while state.cursor_pos > 0 {
                            state.cursor_pos -= 1;
                            if state.cursor_pos == 0 || state.input_buffer[state.cursor_pos - 1] == ' ' as u16 {
                                break;
                            }
                        }
                        state.redraw_input();
                    }
                    VK_RIGHT => {
                        while state.cursor_pos < state.input_buffer.len() {
                            state.cursor_pos += 1;
                            if state.cursor_pos >= state.input_buffer.len() || state.input_buffer[state.cursor_pos] == ' ' as u16 {
                                if state.cursor_pos < state.input_buffer.len() {
                                    state.cursor_pos += 1;
                                }
                                break;
                            }
                        }
                        state.redraw_input();
                    }
                    _ => {}
                }
            } else {
                match vk {
                    VK_RETURN => state.handle_enter(),
                    VK_BACK => state.handle_backspace(),
                    VK_DELETE => state.handle_delete(),
                    VK_LEFT => state.handle_left(),
                    VK_RIGHT => state.handle_right(),
                    VK_UP => state.handle_up(),
                    VK_DOWN => state.handle_down(),
                    VK_HOME => state.handle_home(),
                    VK_END => state.handle_end(),
                    
                    VK_F1 => {
                        state.input_buffer.clear();
                        state.cursor_pos = 0;
                        state.write_console("\r\n");
                        state.execute_internal_command("help");
                        state.print_prompt();
                    }
                    
                    VK_F2 => {
                        let inverted = state.invert_color();
                        state.set_color(inverted);
                        let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
                        if GetConsoleScreenBufferInfo(state.h_stdout, &mut info).is_ok() {
                            let size = info.dwSize.X as u32 * info.dwSize.Y as u32;
                            let mut written = 0u32;
                            let _ = FillConsoleOutputAttribute(state.h_stdout, state.current_color, size, COORD { X: 0, Y: 0 }, &mut written);
                        }
                        state.redraw_input();
                    }
                    
                    VK_F11 => state.toggle_fullscreen(),
                    VK_F12 => state.cycle_transparency(),
                    
                    VK_ESCAPE => {
                        state.clear_screen();
                        state.input_buffer.clear();
                        state.cursor_pos = 0;
                        state.set_cursor_position(0, 0);
                        state.print_prompt();
                    }
                    
                    VK_TAB => {
                        if !state.input_buffer.is_empty() {
                            let current = String::from_utf16_lossy(&state.input_buffer);
                            for cmd in state.history.iter().rev() {
                                if cmd.to_lowercase().starts_with(&current.to_lowercase()) {
                                    state.input_buffer = cmd.encode_utf16().collect();
                                    state.cursor_pos = state.input_buffer.len();
                                    state.redraw_input();
                                    break;
                                }
                            }
                        }
                    }
                    
                    _ => {
                        if ch >= 32 && ch < 65535 {
                            state.handle_char(ch);
                        }
                    }
                }
            }
        }
    }
    
    state.restore();
    std::process::exit(0);
}