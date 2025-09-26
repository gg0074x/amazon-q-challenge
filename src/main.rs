use crossterm::{
    event::{self, Event, KeyCode, KeyEvent},
    terminal::{self, ClearType},
    ExecutableCommand,
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    
    let mut input = String::new();
    
    loop {
        stdout.execute(terminal::Clear(ClearType::All))?;
        stdout.execute(crossterm::cursor::MoveTo(0, 0))?;
        
        println!("Traductor de Bases (tiempo real) - ESC para salir\r");
        println!("\r");
        print!("Número: {}\r", input);
        
        if !input.is_empty() {
            match parse_number(&input) {
                Ok((num, is_negative)) => {
                    if is_negative {
                        let neg_num = -(num as i64);
                        println!("\n\x1B[32m├─ Decimal:     {}\x1B[0m\r", neg_num);
                        println!("\x1B[34m├─ Binario C2:  {:064b}\x1B[0m\r", neg_num as u64);
                        println!("\x1B[35m└─ Hexadecimal: 0x{:X}\x1B[0m\r", neg_num as u64);
                    } else {
                        println!("\n\x1B[32m├─ Decimal:     {}\x1B[0m\r", num);
                        println!("\x1B[34m├─ Binario:     0b{:b}\x1B[0m\r", num);
                        println!("\x1B[35m└─ Hexadecimal: 0x{:X}\x1B[0m\r", num);
                    }
                }
                Err(_) => {
                    println!("\n\x1B[31m└─ Formato inválido\x1B[0m\r");
                }
            }
        }
        
        stdout.flush()?;
        
        if let Event::Key(KeyEvent { code, .. }) = event::read()? {
            match code {
                KeyCode::Esc => break,
                KeyCode::Backspace => { input.pop(); }
                KeyCode::Char(c) => input.push(c),
                _ => {}
            }
        }
    }
    
    terminal::disable_raw_mode()?;
    Ok(())
}

fn parse_number(input: &str) -> Result<(u64, bool), String> {
    let is_negative = input.starts_with('-');
    let num_str = if is_negative { &input[1..] } else { input };
    
    let num = if num_str.starts_with("0b") {
        u64::from_str_radix(&num_str[2..], 2)
            .map_err(|_| "Número binario inválido".to_string())?
    } else if num_str.starts_with("0x") {
        u64::from_str_radix(&num_str[2..], 16)
            .map_err(|_| "Número hexadecimal inválido".to_string())?
    } else {
        num_str.parse::<u64>()
            .map_err(|_| "Número decimal inválido".to_string())?
    };
    
    Ok((num, is_negative))
}
