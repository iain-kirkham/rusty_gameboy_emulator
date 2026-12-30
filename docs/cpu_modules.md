# CPU Module Layout

This project splits CPU internals across focused files under `src/cpu/` while keeping `CPU` behavior unchanged. Each file below exposes a `*Ops` trait implemented on `CPU`, re-exported via `pub(crate) use` in `src/cpu/mod.rs` — see [CPU core & step loop](cpu.md) for how they fit into `step()`.

- `src/cpu/mod.rs`: CPU state (`CPU` struct), `step()` orchestration, and the public entry points (`new`, `step`, trace accessors).
- `src/cpu/execute.rs`: opcode-family execution dispatch (`match` over `Instruction`) and per-family handlers.
- `src/cpu/control_flow.rs` (`ControlFlowOps`): immediate reads and branch/call/return address calculations.
- `src/cpu/stack_interrupts.rs` (`StackInterruptOps`): stack push/pop helpers and interrupt service flow.
- `src/cpu/load.rs` (`LoadOps`): `LD` byte operand reads/writes and byte-load timing/PC increment helpers.
- `src/cpu/arithmetic.rs` (`ArithmeticOps`): arithmetic/logic data-path helpers and flag update routines.
- `src/cpu/fetch_trace.rs` (`FetchTraceOps`): instruction fetch/decode and debug trace output.
- `src/cpu/prefix.rs` (`PrefixOps`): CB-prefixed register/(HL) operand access helpers.

## Visibility Rule

Prefer `pub(super)` for helper methods shared between CPU submodules. Keep methods private when used only inside one file. Keep `pub(crate)` only for external CPU API (`new`, `step`, `is_halted`).

## Behavioral Invariants

- Preserve interrupt ordering and service sequence exactly (`IME` disable -> stack push PC -> clear interrupt -> jump).
- Preserve HALT and HALT-bug behavior exactly.
- Preserve EI delayed-enable timing.
- Preserve stack byte order (push high then low; pop low then high).
- Preserve per-instruction cycle counts and PC advancement rules.

