fn main() {
    let mut counter: i32 = 0;
    let mut value: i32 = 0;
    while value != 10 {
        value = receive_random();
        if value < 4 {
            println!("Low...");
            counter += 1;
        } else if value < 7{
            println!("Middle!");
            counter += 1;
        } else if value < 10{
            println!("High!!");
            counter += 1;
        } else {
            println!("Jackpot!!!");
            counter += 1;
            value = 10;
        }
    }
    measure_luck(counter);
}

fn receive_random() -> i32{
    let x: f32 = rand::random_range(1.0..11.0);
    let y: i32 = x as i32;
    return y;
}

fn measure_luck(integer: i32) {
    if integer > 3 {
        println!("You were UNLUCKY!");
    } else {
        println!("You were LUCKY!");
    }
}
