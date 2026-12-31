fn main(){
    greet("Dhruv");
    let c:i32 = add(15 , 20);
    println!("The addition is {}" , c);
}

fn greet(name: &str){
    println!("hello {}" , name);
}

fn add(a: i32 , b: i32) -> i32{
    let c:i32 = a + b;
    c
}