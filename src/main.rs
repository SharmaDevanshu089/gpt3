fn main() {
    let initial_number= 5;
    let mut count_down_number = 0;
    if initial_number % 2 == 0{
        print!("{} is Even\n",initial_number);
    }
    else {
        print!("{} is Odd\n", initial_number);
    }
    while count_down_number <= initial_number{
        println!("========={}=========\n", count_down_number);
        count_down_number +=1;
    } 
}
