#[derive(Debug)]
pub enum Token {
    Int(i32),
    LParen(),
    RParen(),
    Mult(),
    Div(),
    Add(),
    Sub(),
}

// Scan the input string and return a vector of tokens
fn scan(input: &str) -> Vec<Token> {
    // Convert input string an array of bytes
    let mut stream = input.as_bytes();
    // a Vector of output Tokens
    let mut out = vec![];

    // Scan input array from beginning to end. When we consume a token, we remove it from the head
    // of the input
    while stream.len() > 0 {
        // Read the next byte, always the head
        let next = stream[0];

        match next {
            b'0'..=b'9' => {
                // The stream begins with a digit; `int` returns the parsed integer and the
                // remaining stream
                let (int_res, new_stream) = int(stream);
                // Add the integer to the output Tokens
                out.push(Token::Int(int_res.unwrap()));
                // Update the stream
                stream = new_stream;
                // Skip the rest of the loop logic
                continue;
            },
            // The other tokens are only one character
            b'(' => out.push(Token::LParen()),
            b')' => out.push(Token::RParen()),
            b'*' => out.push(Token::Mult()),
            b'/' => out.push(Token::Div()),
            b'+' => out.push(Token::Add()),
            b'-' => out.push(Token::Sub()),
            // Any unexpected character indicates a parse error, ignored for now
            _ => ()
        }

        stream = &stream[1..];

    }

    out
}

// Scan the input for a number. We expect a sequence of digits, followed by some other input.
// Returns the parsed number, if possible, and the remaining input. If we can't find a number, we
// return None as the number.
fn int(input: &[u8]) -> (Option<i32>, &[u8]) {
    let mut last_idx = 0;

    // Scan until the end of the number
    for (idx, next) in input.iter().enumerate() {
        match next {
            b'0'..=b'9' => last_idx = idx + 1,
            _ => {
                break
            }
        }
    }

    if last_idx == 0 {
        // No input consumed, return None
        (None, input)
    } else {
        // Parse consumed digits as an i32, then return a slice of the remaining input
        let int_str = &input[..last_idx];
        // Convert the digit sequence as a string, then parse it, and assume it's valid
        let int_res = std::str::from_utf8(int_str).unwrap().parse().unwrap();
        (Some(int_res), &input[last_idx..])
    }
}

fn main() {
    let s1 = scan("1 + (50 / 10) * -5");
    println!("{:?}", s1);
}

