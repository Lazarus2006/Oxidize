use std::io::{self , Write};

fn main(){
    let mut s1 = String::new();
    print!("Enter your name: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut s1).expect("Failed to read line");
    println!("Hello {}" , s1)

}