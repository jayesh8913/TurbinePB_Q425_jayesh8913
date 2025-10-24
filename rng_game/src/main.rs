use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("\nHey, let's play the Guessing Game!");
    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("\nGo ahead, take a guess (1 to 100):");
        let mut guess = String::new(); 

        io::stdin()
            .read_line(&mut guess)
            .expect("Oops, couldn't read your input. Weird.");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num, 
            Err(_) => {
                println!(" That didn't look like a valid number. Try again!");
                continue;
            }
        };
        match guess.cmp(&secret_number) {
            Ordering::Less    => println!("A little too low! Need to aim higher."),
            Ordering::Greater => println!("That's too high! Bring it down a notch."),
            Ordering::Equal   => {
                println!(" YES! You absolutely nailed it. Game over!");
                break;
            }
        }
    }
}
