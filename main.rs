use crate::cpu::Cpu;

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

    for _n in 0..program_length {
        let error: u32 = cpu.step().unwrap();
        println!("{:#08X}", error);
    }
    cpu.reset();
}