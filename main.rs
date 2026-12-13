use crate::cpu::Cpu;
use std::io;

mod cpu;

fn main(){

    let program_memory: Vec<u8> = vec![ 0x93, 0x02, 0x73, 0x00,
                                        0x93, 0x42, 0x73, 0x00,
                                        0x93, 0x62, 0x73, 0x00,
                                        0x93, 0x72, 0x73, 0x00,
                                        0x93, 0x12, 0x73, 0x00,
                                        0x93, 0x52, 0x73, 0x00,
                                        0x93, 0x52, 0x73, 0x40,
                                        0x93, 0x22, 0x73, 0x00,
                                        0x93, 0x32, 0x73, 0x00];

    let program_length: usize = program_memory.len() / 4; //RISC-V instructions are 32bytes long each.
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
                let error: u32 = cpu.step().unwrap();
                println!("{:#08X}", error);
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