use std::io::{self, Write};

fn main() {
    println!("Rust 계산기");
    println!("수식을 입력하세요. 예: 12 * (3 + 4) / 2");
    println!("명령: history (기록 보기), clear (기록 지우기), exit (종료)\n");

    let mut history: Vec<(String, f64)> = Vec::new();
    let stdin = io::stdin();

    loop {
        print!("> ");
        if io::stdout().flush().is_err() {
            eprintln!("출력 오류가 발생했습니다.");
            break;
        }

        let mut input = String::new();
        match stdin.read_line(&mut input) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                eprintln!("입력을 읽지 못했습니다: {error}");
                continue;
            }
        }

        let expression = input.trim();
        match expression.to_lowercase().as_str() {
            "" => continue,
            "exit" | "quit" => {
                println!("계산기를 종료합니다.");
                break;
            }
            "history" => {
                if history.is_empty() {
                    println!("계산 기록이 없습니다.");
                } else {
                    for (index, (expr, result)) in history.iter().enumerate() {
                        println!("{}. {} = {}", index + 1, expr, format_number(*result));
                    }
                }
                continue;
            }
            "clear" => {
                history.clear();
                println!("계산 기록을 지웠습니다.");
                continue;
            }
            _ => {}
        }

        match evaluate(expression) {
            Ok(result) if result.is_finite() => {
                println!("= {}", format_number(result));
                history.push((expression.to_owned(), result));
            }
            Ok(_) => println!("오류: 결과가 너무 크거나 유효하지 않습니다."),
            Err(error) => println!("오류: {error}"),
        }
    }
}

fn format_number(number: f64) -> String {
    if number.fract() == 0.0 && number.abs() < 1e15 {
        format!("{number:.0}")
    } else {
        format!("{number}")
    }
}

fn evaluate(expression: &str) -> Result<f64, String> {
    let mut parser = Parser::new(expression);
    let result = parser.parse_expression()?;
    parser.skip_whitespace();
    if parser.position < parser.input.len() {
        return Err(format!("예상하지 못한 입력 '{}'", parser.remaining()));
    }
    Ok(result)
}

struct Parser<'a> {
    input: &'a str,
    position: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self { input, position: 0 }
    }

    fn remaining(&self) -> &str {
        &self.input[self.position..]
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.remaining().chars().next() {
            if !ch.is_whitespace() {
                break;
            }
            self.position += ch.len_utf8();
        }
    }

    fn consume(&mut self, expected: char) -> bool {
        self.skip_whitespace();
        if self.remaining().starts_with(expected) {
            self.position += expected.len_utf8();
            true
        } else {
            false
        }
    }

    fn parse_expression(&mut self) -> Result<f64, String> {
        let mut value = self.parse_term()?;
        loop {
            if self.consume('+') {
                value += self.parse_term()?;
            } else if self.consume('-') {
                value -= self.parse_term()?;
            } else {
                return Ok(value);
            }
        }
    }

    fn parse_term(&mut self) -> Result<f64, String> {
        let mut value = self.parse_unary()?;
        loop {
            if self.consume('*') {
                value *= self.parse_unary()?;
            } else if self.consume('/') {
                let divisor = self.parse_unary()?;
                if divisor == 0.0 {
                    return Err("0으로 나눌 수 없습니다.".to_owned());
                }
                value /= divisor;
            } else if self.consume('%') {
                let divisor = self.parse_unary()?;
                if divisor == 0.0 {
                    return Err("0으로 나머지를 구할 수 없습니다.".to_owned());
                }
                value %= divisor;
            } else {
                return Ok(value);
            }
        }
    }

    fn parse_unary(&mut self) -> Result<f64, String> {
        if self.consume('+') {
            self.parse_unary()
        } else if self.consume('-') {
            Ok(-self.parse_unary()?)
        } else {
            self.parse_atom()
        }
    }

    fn parse_atom(&mut self) -> Result<f64, String> {
        self.skip_whitespace();
        if self.consume('(') {
            let value = self.parse_expression()?;
            if !self.consume(')') {
                return Err("닫는 괄호 ')'가 필요합니다.".to_owned());
            }
            return Ok(value);
        }

        let start = self.position;
        let mut saw_digit = false;
        let mut saw_dot = false;
        while let Some(ch) = self.remaining().chars().next() {
            if ch.is_ascii_digit() {
                saw_digit = true;
                self.position += ch.len_utf8();
            } else if ch == '.' && !saw_dot {
                saw_dot = true;
                self.position += ch.len_utf8();
            } else {
                break;
            }
        }

        if !saw_digit {
            return Err(if self.position == self.input.len() {
                "숫자가 필요합니다.".to_owned()
            } else {
                format!("숫자 또는 괄호가 필요합니다: '{}'", self.remaining())
            });
        }

        self.input[start..self.position]
            .parse::<f64>()
            .map_err(|_| "올바른 숫자가 아닙니다.".to_owned())
    }
}
