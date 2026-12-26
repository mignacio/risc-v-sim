use crate::cpu::Cpu;
use std::io;

mod cpu;

fn main(){
    let program_memory: Vec<u8> = vec![ 0x93, 0x00, 0x00, 0x00,
                                        0x93, 0x02, 0xa0, 0x00,
                                        0x93, 0x80, 0x10, 0x00,
                                        0xe3, 0x9e, 0x50, 0xfe,
                                        0x93, 0x00, 0x00, 0x00,
                                        0x6f, 0xf0, 0xdf, 0xfe];

    let mut cpu: Cpu = Cpu::new(program_memory);

    println!("CPU Initialized...");
    println!("Press s(tep), r(eset) and q(uit).");

    let mut user_input: String = String::new();
    loop{
        user_input.clear();
        io::stdin().read_line(&mut user_input).expect("Failed to read read_line");

        //User can input many chars, its only the first one that it counts.
        let ch: char = user_input.trim().chars().next().unwrap();
        match ch {
            's' => {
                let fetched: Result<u32, cpu::CpuFault>= cpu.step();
                match fetched {
                    Ok(fetched ) => println!("{:#010X}", fetched),
                    Err(fault) => println!("{:?}", fault),
                }
                ;
            },
            'r' => {
                cpu.reset();
                println!("CPU Reset");
            },
            'q' => {
                println!("Program terminated.");
                break;
            },
            _ => todo!(),
        };
    };
}