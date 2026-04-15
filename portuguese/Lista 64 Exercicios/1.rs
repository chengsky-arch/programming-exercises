use std::io;

fn main() {
    let mut input = String::new();

    println!("Type the min stock:");
    io::stdin()
        .read_line(&mut input)
        .expect("Fail to read line");

    let n: i32 = input.trim().parse().expect("Fail to convert to integer");

    input.clear(); 

    println!("Type the max stock:");
    io::stdin()
        .read_line(&mut input)
        .expect("Fail to read line");

    let m: i32 = input.trim().parse().expect("Fail to convert to integer");

    let stock_medium = (n + m) / 2;

    println!("The medium stock is: {}", stock_medium);
}