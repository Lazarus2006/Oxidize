fn largest<T : PartialOrd + Copy> (list: &[T]) -> T{
    let mut largest = list[0];

    for &number in list{
        if number > largest{
            largest = number;
        }
    }
    largest
}

fn main(){
    let numbers:[char ; 5] = ['A' , 'D' , 'E' , 'P' , 'K'];
    println!("{}" , largest(&numbers))
}