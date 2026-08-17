use super::InterruptStackFrame;

macro_rules! int_error {
    ($func:ident, $msg:expr) => {
        pub extern "x86-interrupt" fn $func(frame: InterruptStackFrame, error_code: u32) {
            panic!("{} (code: {}): \n{:#?}", $msg, error_code, frame);
        }
    };
}

macro_rules! int {
    ($func:ident, $msg:expr) => {
        pub extern "x86-interrupt" fn $func(frame: InterruptStackFrame) {
            panic!("{}: \n{:#?}", $msg, frame);
        }
    };
}

int!(divide_by_zero, "#DE Divide by Zero");
int!(debug, "#DB Debug");
int!(nmi, "NMI");
int!(breakpoint, "#BP Breakpoint");
int!(overflow, "#OF Overflow");
int!(bound_range, "#BR Bound Range exceeded");
int!(invalid_opcode, "#UD Invalid Opcode");
int!(device_not_available, "#NM Device Unavailable");
int!(x87_fp, "#MF x87 FP Exception");
int!(machine_check, "#MC Machine Check");
int!(simd_fp, "#XM SIMD FP Exception");

int_error!(double_fault, "#AC Double Fault");
int_error!(invalid_tss, "#TS Invalid TSS");
int_error!(segment_not_present, "#NP Segment not Present");
int_error!(stack_segment_fault, "#SS Stack Segment Fault");
int_error!(general_protection_fault, "#GP General Protection Fault");
int_error!(alignment_check, "#DF Double Fault");

pub extern "x86-interrupt" fn page_fault(frame: InterruptStackFrame, error_code: u32) {
    let cr2: u32;
    unsafe { core::arch::asm!("mov {}, cr2", out(reg) cr2) };

    panic!(
        "#PF Page Fault accessing {} (code: {}): \n{:#?}",
        cr2, error_code, frame
    )
}
