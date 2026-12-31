/*
fn main(){
    let s1  = String::from("hello");
    println!("{}" , s1);
    let s2 = s1.clone();
    println!("{}" , s2);
    println!("{}" , s1)

}
*/

fn main(){
    let s1 = String::from("Dhruv");
    let len = calculate_length(&s1);
    println!("The length of {} is {} characters" , s1 , len);
}

fn calculate_length(s: &String) -> usize{
    s.len()
}