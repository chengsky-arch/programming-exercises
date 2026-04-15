use std::io;

fn main(){
    let mut input = String::new();

    println!("Entry dolar value in real:");
    io::stdin()
        .read_line(&mut input)
        .expect("error to read line");

    let dolar : f32 = input
        .trim()
        .parse()
        .expect("can't read line");

    input.clear();
    
    println!("Entry a value in dolar:");
    io::stdin()
        .read_line(&mut input)
        .expect("error to read line");

    let dolar_value : f32 = input.trim().parse().expect("can't read line");
    input.clear();

    let result = dolar * dolar_value;
    println!("The value in real is: R${}", result);

}