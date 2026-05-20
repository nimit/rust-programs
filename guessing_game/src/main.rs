use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    let num = rand::thread_rng().gen_range(1..=100);
    println!("The generated number: {}", num);

    println!("Guess the number!");

    loop {
        println!("Input your guess");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("You should enter your guess");
        guess = guess.trim().to_string();
        let guess: u32 = match guess.parse() {
            Ok(num) => num,
            Err(_) => {
                if guess == "q" {
                    break;
                }
                continue;
            }
        };
        println!("You guessed: {}", guess);
        match guess.cmp(&num) {
            Ordering::Less => println!("Go higher"),
            Ordering::Greater => println!("Go lower"),
            Ordering::Equal => {
                println!("Correct! Congratulations on winning the game");
                break;
            }
        }
    }
}
