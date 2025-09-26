use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Welcome to Bulls and Cows!");

    let secret_number = rand::thread_rng().gen_range(1..11);

    let mut attemps = 0;

    loop {
        print!("Please input a number: ");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Oops Something went wrong");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please input a valid number");
                continue;
            }
        };

        attemps += 1;

        if guess < 1 || guess > 10 {
            println!("Please input a number between 1 and 10");
            continue;
        }

        match guess.cmp(&secret_number) {
            Ordering::Less => {
                println!("too small");
                if attemps > 5 {
                    println!("tips: you have tried {} times", attemps);
                }
            }

            Ordering::Greater => {
                println!("too big");
                if attemps > 5 {
                    println!("tips: you have tried {} times", attemps);
                }
            }

            Ordering::Equal => {
                println!("Congratulations you're right!");
                println!("tips you have tried {} times", attemps);
                break;
            }
        }
    }
}
