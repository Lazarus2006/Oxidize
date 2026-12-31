#[derive(Debug)]

struct User{
    username:String,
    age:u32,
    active:bool,
}

fn main(){
    let user1 = User{
        username: String::from("Dhruv"), age: 20, active : true
    };
    println!("{} is {} years old and is {}" , user1.username  , user1.age ,user1.active);
    println!("{}" , user1.describe())
}

impl User{
    fn describe(self)-> String {
        format!("{} (active: {})" , self.username , self.active)
    }
}