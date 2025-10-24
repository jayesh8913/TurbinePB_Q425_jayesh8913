fn main() {
    let mut count = 0;
    
    let result = loop {
        count += 1;
        if count == 10 {
            break count * 2;
        }
    };

    println!("Count reached 10.");
    println!("The result returned from the loop is: {}", result);
}
