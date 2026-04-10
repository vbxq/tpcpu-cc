use crate::emit::AsmBuilder;
use crate::error::BackendResult;
use crate::frame::FrameLayout;
use c32_ir::{Program, Type, Value};

use super::emit_values::emit_scalar_value;
use super::helpers::func_label;

pub(super) fn emit_call(
    out: &mut AsmBuilder,
    program: &Program,
    frame: &FrameLayout,
    ret_ty: &Type,
    func_name: &str,
    args: &[Value],
) -> BackendResult<()> {
    // check if target is a variadic function with extra args beyond declared params
    // when this happens the callee writes the return value at sbp-12 (first param slot), which is at stp-4 after ret.
    // after call, swap the return value to the bottom of the arg area, then pop normally.
    let target_func = program.functions.iter().find(|f| f.name == func_name);
    let is_variadic_call =
        target_func.map_or(false, |f| f.is_variadic && args.len() > f.params.len());
    let _declared_params = target_func.map_or(args.len(), |f| f.params.len());

    for arg in args.iter().rev() {
        emit_scalar_value(out, program, frame, arg)?;
    }

    if *ret_ty != Type::Void && args.is_empty() {
        out.line("    push");
    }

    out.line(format!("    {}", func_label(program, func_name)));
    out.line("    call");

    if *ret_ty == Type::Void {
        for _ in 0..args.len() {
            out.line("    pop");
        }
    } else if is_variadic_call {
        // variadic call: the callee writes the return value at its return slot, which overlaps the LAST DECLARED parameter
        // after `ret`
        // stp = stp_before_call - 4 (one slot below the function-address slot that `call` consumed)
        // retval position relative to stp after ret:
        // ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
        //   declared_params <= 1 : stp - 4
        //   declared_params >  1 : stp - declared_params * 4
        // ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
        // le strategy: read retval from the correct offset, pop all N arg slots, then push the retval back
        let n = args.len();
        let dp = _declared_params;
        let retval_off: i32 = if dp <= 1 { -4 } else { -(dp as i32 * 4) };

        // read retval onto the stack (as a new push)
        out.line("    getstp");
        out.line(format!("    ({})", retval_off));
        out.line("    iadd");
        out.line("    mread32");
        // now the stack is: [arg slots...] [retval_copy]
        // we now have retval on top, swap it to the bottom of the arg area, then pop N-1 slots.
        // bottom (:3) is at stp_0 - N*4 where stp_0 is stp after ret
        // current stp = stp_0 + 4 (one push for retval_copy)
        // bottom addr = stp_0 - N*4 = (current_stp - 4) - N*4.
        out.line("    getstp");
        let bot_offset = -(4 + n as i32 * 4);
        out.line(format!("    ({})", bot_offset));
        out.line("    iadd");
        out.line("    mwrite32");
        // now retval is at bottom slot, pop N-1 slots from top
        for _ in 0..n.saturating_sub(1) {
            out.line("    pop");
        }
    } else {
        for _ in 0..args.len().saturating_sub(1) {
            out.line("    pop");
        }
    }

    Ok(())
}

/// emit an indirect call through a function pointer.
/// ABI: identical to a direct call, except the target address is a runtime value instead of a label.
/// tpcpu `call` consumes an address from the stack top
/// sequence: push args (reverse order) -> push fn_ptr_value -> call -> pop args
pub(super) fn emit_call_indirect(
    out: &mut AsmBuilder,
    program: &Program,
    frame: &FrameLayout,
    ret_ty: &Type,
    fn_ptr: &Value,
    args: &[Value],
) -> BackendResult<()> {
    // push arguments in reverse order (same as direct call)
    for arg in args.iter().rev() {
        emit_scalar_value(out, program, frame, arg)?;
    }

    // if non-void with zero args, push a slot for the return value (same convention as direct call)
    if *ret_ty != Type::Void && args.is_empty() {
        out.line("    push");
    }
    // push the function pointer value (target address) and call
    emit_scalar_value(out, program, frame, fn_ptr)?;
    out.line("    call");

    // pop arg slots after return (idem)
    if *ret_ty == Type::Void {
        for _ in 0..args.len() {
            out.line("    pop");
        }
    } else {
        for _ in 0..args.len().saturating_sub(1) {
            out.line("    pop");
        }
    }

    Ok(())
}
