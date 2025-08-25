use std::io;
use std::io::Write;
use std::cmp::Ordering;


fn update(altitude: f64, velocity: f64, f: u32) -> (f64, f64) {
    let velocity = (velocity + 9.8) * 0.99 - (f as f64)/2.0;
    let altitude = altitude - velocity;

    return (altitude, velocity);
}

fn main() {
    println!("Rocket game!");

    let mut altitude: f64 = 2000.0;
    let mut velocity: f64 = 300.0;
    let mut fuel: u32 = 1000;

    loop {
        if fuel == 0 {
            println!("You are out of fuel!");
            println!("Falling at {velocity:.3}m/s at an altitude of {altitude:.3}m");
            break;
        }

        if altitude <= 10.0 { break; }

        println!();
        println!("You are at {altitude:.3}m of altitude");
        println!("You are falling at {velocity:.3}m/s");
        println!("You have {fuel}L of fuel left");
        print!("How much fuel to use to slow you down ? ");
        let _ = io::stdout().flush();

        let mut s = String::new();
        io::stdin().read_line(&mut s).expect("Failed to read line");

        let f = match s.trim().parse::<u32>() {
            Ok(num) => num,
            Err(_) => {
                println!("Please input a number");
                continue;
            }
        };
        
        match f.cmp(&fuel) {
            Ordering::Less|Ordering::Equal => {
               (altitude, velocity) = update(altitude, velocity, f);
               fuel -= f;
            },
            Ordering::Greater => {
                println!("Not enough fuel!");
                continue;
            }
        }
    }

    while altitude > 10.0 {
        (altitude, velocity) = update(altitude, velocity, 0);
    }

    if velocity < 10.0 {
        println!("You survived!!!");
    } else {
        println!("You did not survive... (crashed at {velocity:.3}m/s)");
    }
}

