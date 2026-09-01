use std::{cmp::Ordering, io};
use rand::Rng;

fn main() {
    println!("Welcome to the Number Guessing game");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    println!("The secret number is : {secret_number}");

   

    loop{
        println!("Input the number you guess");

        let mut guess = String::new();
    
        io::stdin().read_line(&mut guess).expect("Error fetching the input from the user");
        println!("The number you guessed {guess}");

        //this is not mutating, but this is redeclaration
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Enter a valid Number");
                continue;
            }
        };

        match guess.cmp(&secret_number){
            Ordering::Less => println!("The number is bigger than your guess"),
            Ordering::Equal=> {
                println!("Thats great you have guessed the number correctly");
                break;
            },
            Ordering::Greater=> println!("You have to reduce your expectations to match the number")
        }
    }


}
