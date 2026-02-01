// Loops => Functions<F11>
// 97-122
enum token{
    Keyword([u8;8]),
    Operator(u8),
    Str_(usize),
    StartComment(),
    EndComment()
}
fn process(wasLetter: bool, wasSlash: bool, wasAsterisk: bool, code: &[u8], usize_: usize, length: usize, mut keyword: [u8;8], isString: bool, isComment: bool, tokens: &mut Vec<token>){
    let mut next = usize_ + 1;
    let mut isStringNext = isString;
    let mut isCommentNext = isComment;
    let mut isLetter = false;
    if (isComment == false) && (isString == false){
        if (((code[usize_]) >= 97) && ((code[usize_]) <= 122)) || ((code[usize_] >= 48) && (code[usize_] <= 57)){
            let mut num = 0;
            while num < keyword.len(){
                if keyword[num] == 0{
                    break;
                }
                num += 1;
            }
            keyword[num] = code[usize_];
            keyword[num + 1] = 0;
            isLetter = true;
        }else{
            if wasLetter {
                println!("KEYWORD ");
                tokens.push(token::Keyword(keyword));
                for integer in 0..(keyword.len()) {
                    print!("{}", keyword[integer] as char);
                    if keyword[integer] == 0 {
                        break;
                    }
                }
                println!("");
                keyword[0] = 0;
            }
        }
        let numbers = [43, 45, 42, 47, 61];
        if code[usize_] == 34{
            isStringNext = true;
            println!("STRING START");
            tokens.push(token::Str_(usize_));
        }else if wasSlash{
            if code[usize_] == 42 {
                isCommentNext = true;
            }
            println!("COMMENT START");
            tokens.push(token::StartComment());
        }else{
            for num_ in numbers{
                if(code[usize_] == num_){
                    println!("OPERATOR {}", code[usize_] as char);
                    break;
                }
            }
            tokens.push(token::Operator(code[usize_]));
        }
    }else if isComment {
        if (code[usize_] == 47)&&(wasAsterisk) {
            isCommentNext = false;
            println!("COMMENT END");
            tokens.push(token::EndComment());
        }
    }else if isString {
        if code[usize_] == 92{
            next += 1;
            println!("ESCAPE");
        }else if code[usize_] == 34{
            isStringNext = false;
            println!("STRING END");
        }
    }
    if next < length {
        process(isLetter, code[usize_] == 47, code[usize_] == 42, code, next, length, keyword, isStringNext, isCommentNext, tokens);
    }
}
fn main(){
    let String_string = "if(){
        32 = 16 + 16        
    }else if(){

    }";
    let string = String_string.to_string();
    let bytes = string.as_bytes();
    process(false, false, false, bytes, 0, bytes.len(), [(0 as u8);8], false, false, &mut vec![]);
}
