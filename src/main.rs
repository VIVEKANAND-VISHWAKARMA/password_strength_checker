use libc::{tcgetattr,tcsetattr, termios , ECHO, TCSANOW , STDIN_FILENO};
use std::io::{self , Read, Write};
use std::thread;
use std::time::Duration;


fn get_password() -> String{
    let mut password = String::new();
    let mut oldt: termios = unsafe { std::mem::zeroed() };
    let mut newt: termios;

    unsafe {
        tcgetattr(STDIN_FILENO , &mut oldt);
        newt = oldt;
        newt.c_lflag &= !ECHO;
        tcsetattr(STDIN_FILENO , TCSANOW, &newt);
    }

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for byte in stdin.bytes(){
        let ch= byte.unwrap() as char;
         
        if ch == '\n'{
            break;
        }
        
        if ch == '\u{7f}' || ch == '\u{8}' {
            if !password.is_empty() {
                password.pop();
                print!("\x08 \x08");
                stdout.flush().unwrap();
            }
        }else{
            password.push(ch);
            print!("*");
            stdout.flush().unwrap();
        }
    }
    
    unsafe {
        tcsetattr(STDIN_FILENO, TCSANOW , &oldt);
    }

    println!();

    password
}

fn main(){
    print!("ENTER YOUR PASSWORD :  ");
    io::stdout().flush().unwrap();
    let password = get_password();
    println!("Password lenght is {} characters", password.len());

    let lowercase = "abcdefghijklmnopqrstuvwxyz";
    let uppercase = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let special = "!@#$%^*()_{}[]\\/,<>|";

    let mut lower_count = 0;
    let mut upper_count = 0;
    let mut special_count = 0;


    for c in password.chars() {
        if lowercase.contains(c){
            lower_count+=1;
        }
        if uppercase.contains(c) {
            upper_count +=1;
        }
        if special.contains(c){
            special_count +=1;
        }
    }

    println!();
    println!("YOU WILL GET TO KNOW THE REVIEW OF YOUR PASSWORD , JUST HAVE A SEC..\n");
    thread::sleep(Duration::from_secs(2));

    if special_count < 2 {
        println!("[*] You should add some more special characters !!");
    }

    if upper_count < 2 {
        println!("[*] There is need for more UPPERCASE!!");
    }

    if lower_count < 2 {
        println!("[*] At least you can put LOWERCASE!");
    }

    if password.len() < 10 {
        println!("[*] Password length above 10 characters is must!!!");
    }

    else {
        println!("\n\n \t \tYOU HAVE A STRONG PASSWORD! ");
    }
}


