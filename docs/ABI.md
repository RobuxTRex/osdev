Routines in the stages 1 and 2 of the OS bootloader must adhere to the calling conventions outlined below.
All routines are documented with more information.

## Registers

- `AX`     -> caller-saved [RETURN]
- `CX`     -> caller-saved
- `DX`     -> caller-saved
- `BX`     -> callee-saved
- `SI`     -> callee-saved
- `DI`     -> callee-saved
- `BP`     -> callee-saved [FRAMEPTR]
- `SP`     -> callee preserved
- `EFLAGS` -> caller-saved; case-by-case basis
- `DS`     -> callee-saved
- `ES`     -> caller-saved

Where:

**Caller-saved** -> The routine may destroy any value in this register; save before calling if required afterwards.

**Callee-saved** -> The function must restore this before returning.

## Interrupts
Routines must declare whether the IF is modified during execution.

If the IF is set to 0, then it is the caller's responsibility to appropriately `pushf` and `popf` if state must be preserved,
but they must be mindful of the potential of other EFLAGS being set by the routine before overriding them.
