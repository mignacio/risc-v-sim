pub struct Registers {
    regs: [u32; 32],
    program_counter: u32,
}

impl Registers {
    fn print(&self) {
        for reg in self.regs.chunks_exact(4).enumerate(){
            println!{"{:#010X} {:#010X} {:#010X} {:#010X}", reg.1[0], reg.1[1], reg.1[2], reg.1[3]};
        }
        println!("PC: {:#010X}", self.program_counter);
    }

    fn set(&mut self, index: usize, val: u32) {
        // Register x0 is always 0, cannot be set to a different value.
        if index != 0 {
            self.regs[index] = val;
        }
    }

    fn get(&self, index:usize) -> u32 {
        self.regs[index]
    }

    fn clear(&mut self, index: usize) {
        self.regs[index] = 0;
    }

    fn clear_all(&mut self) {
        for indx in 0..32 {
            self.clear(indx);
        }
        self.program_counter = 0;
    }

    fn step(&mut self, branch_target: &Option<u32>) {
        if let Some(target) = branch_target {
            self.program_counter = *target;
        } else {
            self.program_counter+=4;
        }
    }
}

pub struct Cpu {
    regs: Registers,
    memory: Vec<u8>,
}

#[derive(Debug)]
pub enum CpuFault {
    MisalignedAddress,
    AddressOutOfBounds,
    DecodeError,
    ExecuteError,
}

const MEM_SIZE: u32 = 0xFFFFFFFF; //Placeholder for now
impl Cpu {

    pub fn new(memory: Vec<u8>) -> Self {
        Self {
            regs: Registers {
                regs: [0; 32],
                program_counter: 0,
            },
            memory,
        }
    }

    pub fn reset(&mut self) {
        self.regs.clear_all();
    }

    pub fn step(&mut self) -> Result<u32, CpuFault> {
        // Is PC byte aligned?
        if self.regs.program_counter % 4 != 0 {
            return Err(CpuFault::MisalignedAddress);
        }
        // Is it inside memory boundaries?
        else if self.regs.program_counter > MEM_SIZE {
            return Err(CpuFault::AddressOutOfBounds)
        }
        let fetch0: u8 = self.fetch(self.regs.program_counter)?;
        let fetch1: u8 = self.fetch(self.regs.program_counter+1)?;
        let fetch2: u8 = self.fetch(self.regs.program_counter+2)?;
        let fetch3: u8 = self.fetch(self.regs.program_counter+3)?;
        let fetch_res: u32 = u32::from_le_bytes([fetch0, fetch1, fetch2, fetch3]);
        let decoded: DecodedInst = self.decode(fetch_res)?;
        let branch_target: Option<u32> = self.execute(decoded);
        self.regs.step(&branch_target);
        self.regs.print();
        Ok(fetch_res)
    }

    fn fetch(&mut self, program_counter: u32) -> Result<u8, CpuFault> {
        let res:Option<&u8> = self.memory.get(program_counter as usize);
        match res {
            Some(value) => Ok(*value),
            None => Ok(0),
        }
    }

    fn decode(&mut self, raw_inst: u32) -> Result<DecodedInst, CpuFault>{
        DecodedInst::decode(raw_inst)
            .map_err(|_| CpuFault::DecodeError)
    }

    fn execute(&mut self, decoded_inst: DecodedInst) -> Option<u32> {
        match decoded_inst.opcode {
            0b011_0011 => {
                self.exe_type_r(decoded_inst); //type R
                None
            },
            0b010_0011 => todo!(), //type S
            0b001_0011 => {
                self.exe_type_i(decoded_inst); //type I
                None
            }
            0b111_0011 => todo!(), //type I
            0b000_0011 => todo!(), //type I too
            0b110_0011 => self.exe_type_b(decoded_inst), //type B/J/I
            0b110_1111 => self.exe_type_j(decoded_inst),
            0b011_0111 => todo!(), //type U
            _ => None
        }
    }
    #[allow(dead_code)]
    pub fn load_memory(&mut self, memory: Vec<u8>){
        self.memory = memory;
    }

    fn exe_type_r(&mut self, decoded_inst: DecodedInst){
        if decoded_inst.funct7 == 0b000_0000 {
            match decoded_inst.funct3 {
                0b000 => add(self, &decoded_inst),
                0b111 => and(self, &decoded_inst),
                0b110 => or(self, &decoded_inst),
                0b100 => xor(self, &decoded_inst),
                0b001 => sll(self, &decoded_inst),
                0b101 => srl(self, &decoded_inst),
                0b010 => slt(self, &decoded_inst),
                0b011 => sltu(self, &decoded_inst),
                _ => todo!(),
            };
        }else if decoded_inst.funct7 == 0b010_0000 {
            match decoded_inst.funct3{
                0b000 => sub(self, &decoded_inst),
                0b101 => sra(self, &decoded_inst),
                _ => todo!()
            };
        }
    }

    fn exe_type_i(&mut self, decoded_inst: DecodedInst){
        match decoded_inst.funct3 {
            0b000 => addi(self, &decoded_inst),
            0b100 => xori(self, &decoded_inst),
            0b110 => ori(self, &decoded_inst),
            0b111 => andi(self, &decoded_inst),
            0b001 => slli(self, &decoded_inst),
            0b101 => srai(self, &decoded_inst),
            0b010 => slti(self, &decoded_inst),
            0b011 => sltiu(self, &decoded_inst),
            8_u32..=u32::MAX => todo!(),
        };
    }

    fn exe_type_b(&mut self, decoded_inst: DecodedInst) -> Option<u32>{
        match decoded_inst.funct3 {
            0b000 => beq(self, &decoded_inst),
            0b001 => bne(self, &decoded_inst),
            0b100 => blt(self, &decoded_inst),
            0b110 => bltu(self, &decoded_inst),
            0b101 => bge(self, &decoded_inst),
            0b111 => bgeu(self, &decoded_inst),
            2_u32..=3_u32 | 8_u32..=u32::MAX => None,
        }
    }

    fn exe_type_j(&mut self, decoded_inst: DecodedInst) -> Option<u32>{
        jal(self, &decoded_inst)
    }
}

#[allow(dead_code)]
pub fn nop(_cpu: &mut Cpu, _instruction: &DecodedInst){

}

//RV32I instruction set functions sorted by opcode.
// TYPE R - OPCODE 0110011
#[allow(dead_code)]
pub fn add(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1: u32 = cpu.regs.get(instruction.rs1 as usize);
    let operand2: u32 = cpu.regs.get(instruction.rs2 as usize);
    cpu.regs.set(instruction.rd as usize, operand1 + operand2);
}
#[allow(dead_code)]
pub fn sub(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1: u32 = cpu.regs.get(instruction.rs1 as usize);
    let operand2: u32 = cpu.regs.get(instruction.rs2 as usize);
    cpu.regs.set(instruction.rd as usize, operand1 - operand2);
}
#[allow(dead_code)]
pub fn xor(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1: u32 = cpu.regs.get(instruction.rs1 as usize);
    let operand2: u32 = cpu.regs.get(instruction.rs2 as usize);
    cpu.regs.set(instruction.rd as usize, operand1 ^ operand2);
}
#[allow(dead_code)]
pub fn or(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    cpu.regs.set(instruction.rd as usize, operand1 | operand2);
}
#[allow(dead_code)]
pub fn and(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    cpu.regs.set(instruction.rd as usize, operand1 & operand2);
}
#[allow(dead_code)]
pub fn sll(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    // Logical shift left source1 by the value stored in the lowest 5 bits of source2.
    cpu.regs.set(instruction.rd as usize, operand1 << (operand2 & 0x20));
}
#[allow(dead_code)]
pub fn srl(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    // Logical shift right source1 by the value stored in the lowest 5 bits of source2.
    cpu.regs.set(instruction.rd as usize, operand1 >> (operand2 & 0x20));
}
#[allow(dead_code)]
pub fn sra(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    // Arithmetic shift right source1 by the value stored in the lowest 5 bits of source2.
    //TODO: Rust seems to chose arithmetic or logic shift automatically. So I think both source needs to be signed.
    cpu.regs.set(instruction.rd as usize, operand1 >> (operand2 & 0x20));
}
#[allow(dead_code)]
pub fn slt(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    
    let result = if operand1 < operand2 { 1 } else { 0};
    cpu.regs.set(instruction.rd as usize, result);
}
#[allow(dead_code)]
pub fn sltu(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    
    let result = if operand1 < operand2 { 1 } else { 0};
    cpu.regs.set(instruction.rd as usize, result);
}

// TYPE - I OPCODE 0010011
#[allow(dead_code)]
pub fn addi(cpu: &mut Cpu, instruction: &DecodedInst){
    let rs1: u32 = cpu.regs.get(instruction.rs1 as usize);
    cpu.regs.set(instruction.rd as usize, rs1 + instruction.imm as u32);
    println!("ADDI");
}
#[allow(dead_code)]
pub fn xori(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1.try_into().unwrap());
    cpu.regs.set(instruction.rd as usize, operand1 ^ instruction.imm as u32);
    println!("XORI");
}
#[allow(dead_code)]
pub fn andi(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    cpu.regs.set(instruction.rd as usize, operand1 & instruction.imm as u32);
    println!("ANDI");
}
#[allow(dead_code)]
pub fn ori(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    cpu.regs.set(instruction.rd as usize, operand1 | instruction.imm as u32);
    println!("ORI");
}
#[allow(dead_code)]
pub fn slli(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    cpu.regs.set(instruction.rd as usize, operand1 << (instruction.imm & 0x20));
    println!("SLLI");
}
#[allow(dead_code)]
pub fn srli(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    cpu.regs.set(instruction.rd as usize, operand1 >> (instruction.imm & 0x20));
    println!("SRLI");
}
#[allow(dead_code)]
pub fn srai(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    cpu.regs.set(instruction.rd as usize, operand1 >> (instruction.imm & 0x20));
    println!("SRLI/SRAI");
}
#[allow(dead_code)]
pub fn slti(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    
    let result = if operand1 < instruction.imm as u32 { 1 } else { 0}; //Check casting!
    cpu.regs.set(instruction.rd as usize, result);
    println!("SLTI");
}
#[allow(dead_code)]
pub fn sltiu(cpu: &mut Cpu, instruction: &DecodedInst){
    let operand1 = cpu.regs.get(instruction.rs1 as usize) as u32;
    
    let result = if operand1 < instruction.imm as u32 { 1 } else { 0};
    cpu.regs.set(instruction.rd as usize, result);
    println!("SLTIU");
}

// TYPE I - OPCODE 00000011
#[allow(dead_code)]
pub fn lb(){}
#[allow(dead_code)]
pub fn lh(){}
#[allow(dead_code)]
pub fn lw(){}
#[allow(dead_code)]
pub fn lbu(){}
#[allow(dead_code)]
pub fn lhu(){}


// TYPE S - OPCODE 0100011
#[allow(dead_code)]
pub fn sb(){}
#[allow(dead_code)]
pub fn sh(){}
#[allow(dead_code)]
pub fn sw(){}

// TYPE B - OPCODE 1100011
#[allow(dead_code)]
pub fn beq(cpu: &mut Cpu, instruction: &DecodedInst) -> Option<u32>{
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    if operand1 == operand2
    {
        let mut offset: i32 = 0;
        if (instruction.imm >> 12) == 1 {
            // is negative
            offset = (instruction.imm | 0xffffffff << 13) as i32;
        }

        if offset.is_negative() {
            Some(cpu.regs.program_counter - offset.abs() as u32)
            // cpu.regs.program_counter -= offset.abs() as u32;
        } else {
            Some(cpu.regs.program_counter + offset as u32)
            // cpu.regs.program_counter += instruction.imm;
        }
    } else {
        None
    }
}
#[allow(dead_code)]
pub fn bne(cpu: &mut Cpu, instruction: &DecodedInst) -> Option<u32>{
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    if operand1 != operand2
    {
        let mut offset: i32 = 0;
        if (instruction.imm >> 12) == 1 {
            // is negative
            offset = (instruction.imm | 0xffffffff << 13) as i32;
        }

        if offset.is_negative() {
            Some(cpu.regs.program_counter - offset.abs() as u32)
            // cpu.regs.program_counter -= offset.abs() as u32;
        } else {
            Some(cpu.regs.program_counter + offset as u32)
            // cpu.regs.program_counter += instruction.imm;
        }
    } else {
        None
    }
}
#[allow(dead_code)]
pub fn blt(cpu: &mut Cpu, instruction: &DecodedInst) -> Option<u32>{
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    if operand1 < operand2
    {
        let mut offset: i32 = 0;
        if (instruction.imm >> 12) == 1 {
            // is negative
            offset = (instruction.imm | 0xffffffff << 13) as i32;
        }

        if offset.is_negative() {
            Some(cpu.regs.program_counter - offset.abs() as u32)
            // cpu.regs.program_counter -= offset.abs() as u32;
        } else {
            Some(cpu.regs.program_counter + offset as u32)
            // cpu.regs.program_counter += instruction.imm;
        }
    } else {
        None
    }
}
#[allow(dead_code)]
pub fn bge(cpu: &mut Cpu, instruction: &DecodedInst) -> Option<u32>{
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    if operand1 > operand2
    {
        let mut offset: i32 = 0;
        if (instruction.imm >> 12) == 1 {
            // is negative
            offset = (instruction.imm | 0xffffffff << 13) as i32;
        }

        if offset.is_negative() {
            Some(cpu.regs.program_counter - offset.abs() as u32)
            // cpu.regs.program_counter -= offset.abs() as u32;
        } else {
            Some(cpu.regs.program_counter + offset as u32)
            // cpu.regs.program_counter += instruction.imm;
        }
    } else {
        None
    }
}
#[allow(dead_code)]
pub fn bltu(cpu: &mut Cpu, instruction: &DecodedInst) -> Option<u32>{
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    if operand1 < operand2
    {
        let mut offset: i32 = 0;
        if (instruction.imm >> 12) == 1 {
            // is negative
            offset = (instruction.imm | 0xffffffff << 13) as i32;
        }

        if offset.is_negative() {
            Some(cpu.regs.program_counter - offset.abs() as u32)
            // cpu.regs.program_counter -= offset.abs() as u32;
        } else {
            Some(cpu.regs.program_counter + offset as u32)
            // cpu.regs.program_counter += instruction.imm;
        }
    } else {
        None
    }
}
#[allow(dead_code)]
pub fn bgeu(cpu: &mut Cpu, instruction: &DecodedInst) -> Option<u32>{
    let operand1 = cpu.regs.get(instruction.rs1 as usize);
    let operand2 = cpu.regs.get(instruction.rs2 as usize);
    if operand1 != operand2
    {
        let mut offset: i32 = 0;
        if (instruction.imm >> 12) == 1 {
            // is negative
            offset = (instruction.imm | 0xffffffff << 13) as i32;
        }

        if offset.is_negative() {
            Some(cpu.regs.program_counter - offset.abs() as u32)
            // cpu.regs.program_counter -= offset.abs() as u32;
        } else {
            Some(cpu.regs.program_counter + offset as u32)
            // cpu.regs.program_counter += instruction.imm;
        }
    } else {
        None
    }
}

// TYPE J/I - OPCODE 1101111
#[allow(dead_code)]
pub fn jal(cpu: &mut Cpu, instruction: &DecodedInst) -> Option<u32>{
    cpu.regs.set(instruction.rd as usize, cpu.regs.program_counter + 4);

    let offset: i32;
    if (instruction.imm >> 19) == 1 {
        // is negative
        offset = (instruction.imm | 0xffffffff << 19) as i32;
    } else {
        offset = instruction.imm as i32;
    }

    if offset.is_negative() {
        Some(cpu.regs.program_counter - offset.abs() as u32)
    } else {
        Some(cpu.regs.program_counter + offset as u32)
    }
}
#[allow(dead_code)]
pub fn jalr(){
    //TODO
}

// TYPE U - OPCODE 0110111
#[allow(dead_code)]
pub fn lui(){}
#[allow(dead_code)]
pub fn auipc(){}

// TYPE I - OPCODE 1110011
#[allow(dead_code)]
pub fn ecall(){
    //TODO: Raises EnvironmentCall
}
#[allow(dead_code)]
pub fn ebreak(){
    //TODO: Raises Breakpoint
}

// OPCODE 0000111 (TODO: confirm opcode for this instruction)
#[allow(dead_code)]
pub fn fence(){}

pub struct DecodedInst{
    pub raw_inst:   u32, // Raw instruction.
    pub opcode:     u32, // Opcode field.
    pub rs1:        u32, // Source register 1.
    pub rs2:        u32, // Source register 2.
    pub rd:         u32, // Destination register.
    pub imm:        u32, // Sign extended immediate value for I type.
    pub funct3:     u32, // Sub-function value I type.
    pub funct7:     u32, // Sub-function value R type
}

impl DecodedInst {
    pub fn decode(coded_inst: u32) -> Result<DecodedInst, String> {
        let opcode: u32 = coded_inst & 0b0000000000000000000000001111111;
        match opcode {
            0b011_0011 => Ok(decode_r_type(coded_inst)),
            0b001_0011 | 0b000_0011 | 0b110_0111 | 0b111_0011 => Ok(decode_i_type(coded_inst)),
            0b010_0011 => Ok(decode_s_type(coded_inst)),
            0b110_0011 => Ok(decode_b_type(coded_inst)),
            0b011_0111 | 0b00_10111 => Ok(decode_u_type(coded_inst)),
            0b110_1111 => Ok(decode_j_type(coded_inst)),
            _ => Err("Instruction could not be decoded".to_string()),
        }
    }
    // Function to print the decoded instruction in a human readable way.
    #[allow(dead_code)]
    pub fn to_string(&self) -> String{
        format!("raw_inst: {:#032b}\n\
                    opcode:   {:#032b}\n\
                    rd:       {:#032b}\n\
                    rs1 as usize:      {:#032b}\n\
                    rs2 as usize:      {:#032b}\n\
                    imm:      {:#032b}\n\
                    funct3:   {:#032b}\n\
                    funct7:   {:#032b}", self.raw_inst, self.opcode, self.rd, self.rs1 as usize, self.rs2 as usize, self.imm, self.funct3, self.funct7)
    }
}

#[allow(dead_code)]
fn decode_r_type(coded_inst: u32) -> DecodedInst{
    DecodedInst{
        raw_inst: coded_inst,
        opcode: (coded_inst & 0b0000000000000000000000001111111),
        rd:     (coded_inst & 0b0000000000000000000111110000000) >> 7,
        rs1:    (coded_inst & 0b0000000000011111000000000000000) >> 15,
        rs2:    (coded_inst & 0b0000000111100000000000000000000) >> 20,
        imm: 0,
        funct3: (coded_inst & 0b0000000000000000111000000000000) >> 12,
        funct7: (coded_inst & 0b1111111000000000000000000000000) >> 24
    }
}

#[allow(dead_code)]
fn decode_i_type(coded_inst: u32) -> DecodedInst{
    DecodedInst{
        raw_inst: coded_inst,
        opcode: (coded_inst & 0b0000000000000000000000001111111),
        rd:     (coded_inst & 0b0000000000000000000111110000000) >> 7,
        rs1:    (coded_inst & 0b0000000000011111000000000000000) >> 15,
        rs2:    0,
        imm:    (coded_inst & 0b1111111111100000000000000000000) >> 20,
        funct3: (coded_inst & 0b0000000000000000111000000000000) >> 12,
        funct7: 0
    }
}

#[allow(dead_code)]
fn decode_s_type(coded_inst: u32) -> DecodedInst{
    DecodedInst{
        raw_inst: coded_inst,
        opcode: (coded_inst & 0b0000000000000000000000001111111),
        rd:     0,
        rs1:    (coded_inst & 0b0000000000011111000000000000000) >> 15,
        rs2:    (coded_inst & 0b0000000111100000000000000000000) >> 20,
        imm:    ((coded_inst & 0b1111111000000000000000000000000) >> 17  | (coded_inst & 0b0000000000000000000111110000000) >> 7),
        funct3: (coded_inst & 0b0000000000000000111000000000000) >> 12,
        funct7: 0
    }
}

#[allow(dead_code)]
fn decode_b_type(coded_inst: u32) -> DecodedInst{
    DecodedInst{
        raw_inst: coded_inst,
        opcode: (coded_inst  & 0b00000000000000000000000001111111),
        rd:     0,
        rs1:    (coded_inst  & 0b00000000000011111000000000000000) >> 15,
        rs2:    (coded_inst  & 0b00000000111100000000000000000000) >> 20,
        imm:    ((coded_inst & 0b10000000000000000000000000000000) >> 19 | //31     imm[12]
                 (coded_inst & 0b00000000000000000000000010000000) << 4  | //7      imm[11]
                 (coded_inst & 0b01111110000000000000000000000000) >> 20 | //30-25  imm[10:5]
                 (coded_inst & 0b00000000000000000000111100000000) >> 7),  //11-8   imm[4:1]
        funct3: (coded_inst  & 0b00000000000000000111000000000000) >> 12,
        funct7: 0
    }
}

#[allow(dead_code)]
fn decode_u_type(coded_inst: u32) -> DecodedInst{
    DecodedInst{
        raw_inst: coded_inst,
        opcode: (coded_inst & 0b0000000000000000000000001111111),
        rd:     (coded_inst & 0b0000000000000000000111110000000) >> 7,
        rs1:    0,
        rs2:    0,
        imm:    ((coded_inst & 0b1111111111111111111000000000000) >> 12),
        funct3: 0,
        funct7: 0
    }
}

#[allow(dead_code)]
fn decode_j_type(coded_inst: u32) -> DecodedInst{
    DecodedInst{
        raw_inst: coded_inst,
        opcode: (coded_inst & 0b00000000000000000000000001111111),
        rd:     (coded_inst & 0b00000000000000000000111110000000) >> 7,
        rs1:    0,
        rs2:    0,
        imm:    (coded_inst & 0b10000000000000000000000000000000) >> 12 |
                (coded_inst & 0b00000000000011111111000000000000) |
                (coded_inst & 0b00000000000100000000000000000000) >> 9 |
                (coded_inst & 0b01111111111000000000000000000000) >> 20,
        funct3: 0,
        funct7: 0
    }
}