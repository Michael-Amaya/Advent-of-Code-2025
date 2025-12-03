fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file name>", args[0].clone());
        std::process::exit(1);
    }

    let file_contents = std::fs::read_to_string(args[1].clone())?;
    let mut dial_p1:u8 = 50;
    let mut num_zeros_p1: u32 = 0;
    for line in file_contents.split("\n") {
        if line.is_empty() {
            continue;
        }
        let line = line.trim();
        let left_right = line.chars().next().unwrap();
        let mut fun_to_use: fn(u8, u32) -> u8 = |_, _| { eprintln!("no function assigned"); 0 };
        match left_right {
            'L' => {
                fun_to_use = sub_p1
            }
            'R' => {
                fun_to_use = add_p1
            }
            _ => {
                eprintln!("Error with direction????");
                std::process::exit(1);
            }
        }

        let mut line_string = line.to_string();
        line_string.retain(|c| c != 'L' && c != 'R');
        let Ok(number) = line_string.parse::<u32>() else {
            eprintln!("Got an error with parsing the following: {}", line_string);
            std::process::exit(1);
        };
        dial_p1 = fun_to_use(dial_p1, number);
        if dial_p1 == 0 {
            num_zeros_p1 += 1;
        }
    }

    println!("Got {} zeros for part 1!", num_zeros_p1);


    let mut dial_p2:u8 = 50;
    let mut num_zeros_p2: u32 = 0;
    for line in file_contents.split("\n") {
        if line.is_empty() {
            continue;
        }
        let line = line.trim();
        let left_right = line.chars().next().unwrap();
        let mut fun_to_use: fn(u8, u32) -> (u8, u32) = |_, _| { eprintln!("no function assigned"); (0, 0) };
        match left_right {
            'L' => {
                fun_to_use = sub_p2
            }
            'R' => {
                fun_to_use = add_p2
            }
            _ => {
                eprintln!("Error with direction????");
                std::process::exit(1);
            }
        }

        let mut line_string = line.to_string();
        line_string.retain(|c| c != 'L' && c != 'R');
        let Ok(number) = line_string.parse::<u32>() else {
            eprintln!("Got an error with parsing the following: {}", line_string);
            std::process::exit(1);
        };
        let (new_num, num_zeros_past) = fun_to_use(dial_p2, number);
        dial_p2 = new_num;
        num_zeros_p2 += num_zeros_past
    }

    println!("Got {} zeros for part 2", num_zeros_p2);
    Ok(())
}

fn add_p1(original: u8, to_add: u32) -> u8 {
    ((original as i32 + to_add as i32) % 100) as u8
}

fn sub_p1(original: u8, to_sub: u32) -> u8 {
    ((((original as i32 - to_sub as i32) % 100) + 100i32) % 100i32) as u8
}

fn add_p2(original: u8, to_add: u32) -> (u8, u32) {
    let mut current_dial = original;
    let mut num_zeros = 0;
    for i in 0..to_add {
        if current_dial + 1 > 99 {
            current_dial = 0;
        } else {
            current_dial += 1;
        }

        if current_dial == 0 {
            num_zeros += 1;
        }
    }

    (current_dial, num_zeros)
}

fn sub_p2(original: u8, to_sub: u32) -> (u8, u32) {
    let mut current_dial = original as i32;
    let mut num_zeros = 0;
    for i in 0..to_sub {
        if current_dial - 1 < 0 {
            current_dial = 99;
        } else {
            current_dial -= 1;
        }
        if current_dial == 0 {
            num_zeros += 1;
        }
    }


    (current_dial as u8, num_zeros)
}
