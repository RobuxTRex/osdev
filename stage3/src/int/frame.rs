use core::fmt::Debug;

#[repr(C)]
pub struct InterruptStackFrame {
    pub instruction_pointer: u32,
    pub code_segment: u32,
    pub cpu_flags: u32,
    pub stack_pointer: u32,
    pub stack_segment: u32,
}

impl Debug for InterruptStackFrame {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let ip = self.instruction_pointer;
        let cs = self.code_segment;
        let flags = self.cpu_flags;
        let sp = self.stack_pointer;
        let ss = self.stack_segment;

        f.debug_struct("InterruptStackFrame")
            .field("instruction_pointer", &ip)
            .field("code_segment", &cs)
            .field("cpu_flags", &flags)
            .field("stack_pointer", &sp)
            .field("stack_segment", &ss)
            .finish()
    }
}
