//Work in Progress WIP

use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

struct Rng {
    seed: u64,
}

impl Rng {
    fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards")
            .subsec_nanos() as u64;
        Self { seed: nanos }
    }

    // Simple Xorshift algorithm to pick random items without external crates
    fn next_index(&mut self, max: usize) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed as usize) % max
    }
}

fn main() {
    let mut rng = Rng::new();

    let adjectives = ["Neon", "Silent", "Chrome", "Null", "Quantum", "Rusty", "Ghost"];
    let nouns = ["Viper", "Daemon", "Byte", "Cipher", "Specter", "Circuit", "Protocol"];

    let line1 = [
        "Neon rain falls down",
        "Silent wires hum",
        "Data streams collide",
        "Chrome reflects the dark",
    ];
    let line2 = [
        "Memory leaks in the void",
        "Zero-cost abstractions glow",
        "The compiler guards the gate",
        "Packets race through fiber veins",
    ];
    let line3 = [
        "System reboots now",
        "Code outlives the flesh",
        "Borrow checker wins",
        "Ghost inside the shell",
    ];

    println!("=== CYBERPUNK IDENTITY & HAIKU GENERATOR ===");

    loop {
        print!("\nEnter your first name (or 'q' to quit): ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let name = input.trim();

        if name.eq_ignore_ascii_case("q") {
            println!("Disconnecting...");
            break;
        }

        if name.is_empty() {
            continue;
        }

        let adj = adjectives[rng.next_index(adjectives.len())];
        let noun = nouns[rng.next_index(nouns.len())];
        let h1 = line1[rng.next_index(line1.len())];
        let h2 = line2[rng.next_index(line2.len())];
        let h3 = line3[rng.next_index(line3.len())];

        println!("\n> Operative: {} // Alias: [{} {}]", name, adj, noun);
        println!("> Encrypted Haiku:");
        println!("    {}", h1);
        println!("    {}", h2);
        println!("    {}", h3);
    }
}


//How to run it

//1. Create a new project in your terminal:bash

//cargo new cyber_haiku
//cd cyber_haiku

//Use code with caution.
//2. Replace the contents of src/main.rs with the code above.
//3. Run it:bash

//cargo run
