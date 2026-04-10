//! C32 IR pretty printer.
//! Human-readable text representation of our C32 IR.

use c32_ir::*;

/// Formats a C32 program as readable text.
pub fn format_program(program: &Program) -> String {
    let mut out = String::new();

    for s in &program.structs {
        out.push_str(&format_struct(s));
    }

    if !program.structs.is_empty() && !program.globals.is_empty() {
        out.push('\n');
    }

    for g in &program.globals {
        out.push_str(&format_global(g));
    }

    if !program.globals.is_empty() && !program.functions.is_empty() {
        out.push('\n');
    }

    for f in &program.functions {
        out.push_str(&format_function(f));
    }

    out
}

fn format_struct(s: &StructDef) -> String {
    let mut out = format!("struct {} {{", s.name);
    for field in &s.fields {
        out.push_str(&format!(
            "  {}: {} @ {},",
            field.name,
            fmt_type(&field.ty),
            field.offset
        ));
    }
    out.push_str(&format!("}} [size={}, align={}]\n", s.size, s.align));
    out
}

fn format_global(g: &Global) -> String {
    let init_str = match &g.init {
        GlobalInit::Zero => "zero".to_string(),
        GlobalInit::Const(c) => format!("{:?}", c),
        GlobalInit::Array(elems) => {
            let parts: Vec<String> = elems.iter().map(|e| format!("{:?}", e)).collect();
            format!("[{}]", parts.join(", "))
        }
        GlobalInit::Struct(fields) => {
            let parts: Vec<String> = fields.iter().map(|f| format!("{:?}", f)).collect();
            format!("{{{}}}", parts.join(", "))
        }
        GlobalInit::StructArray(elems) => {
            let parts: Vec<String> = elems
                .iter()
                .map(|fields| {
                    let inner: Vec<String> = fields.iter().map(|f| format!("{:?}", f)).collect();
                    format!("{{{}}}", inner.join(", "))
                })
                .collect();
            format!("[{}]", parts.join(", "))
        }
    };
    let const_str = if g.is_const { " const" } else { "" };
    format!(
        "global{} {}: {} = {}\n",
        const_str,
        g.name,
        fmt_type(&g.ty),
        init_str
    )
}

fn format_function(f: &Function) -> String {
    let mut out = format!(
        "fn {} ({}) -> {}\n",
        f.name,
        f.params
            .iter()
            .map(|p| {
                let ty = &f.locals[p.0 as usize].ty;
                format!("%{}: {}", p.0, fmt_type(ty))
            })
            .collect::<Vec<_>>()
            .join(", "),
        fmt_type(&f.ret_ty)
    );

    // Locals
    if !f.locals.is_empty() {
        out.push_str("  locals:\n");
        for l in &f.locals {
            out.push_str(&format!("    %{}: {}\n", l.id.0, fmt_type(&l.ty)));
        }
    }

    // Blocks
    for b in &f.blocks {
        out.push_str(&format_block(b));
    }

    out
}

fn format_block(b: &Block) -> String {
    let mut out = format!("  block{}:\n", b.id.0);
    for inst in &b.insts {
        out.push_str(&format!("    {}\n", format_inst(inst)));
    }
    out.push_str(&format!("    {}\n", format_terminator(&b.terminator)));
    out
}

fn format_inst(i: &Inst) -> String {
    match i {
        Inst::Const { result, ty, value } => {
            format!("%{} = const {} {:?}", result.0, fmt_type(ty), value)
        }
        Inst::GlobalAddr { result, name } => {
            format!("%{} = global_addr @{}", result.0, name)
        }
        Inst::Cast {
            result,
            op,
            ty_src,
            src: _,
            ty_dst,
        } => {
            format!(
                "%{} = cast {:?} {} -> {}",
                result.0,
                op,
                fmt_type(ty_src),
                fmt_type(ty_dst)
            )
        }
        Inst::BinOp {
            result,
            op,
            ty,
            lhs,
            rhs,
        } => {
            format!(
                "%{} = {:?} {} {:?}, {:?}",
                result.0,
                op,
                fmt_type(ty),
                lhs,
                rhs
            )
        }
        Inst::BitOp {
            result,
            op,
            ty,
            lhs,
            rhs,
        } => {
            format!(
                "%{} = {:?} {} {:?}, {:?}",
                result.0,
                op,
                fmt_type(ty),
                lhs,
                rhs
            )
        }
        Inst::Shift {
            result,
            op,
            ty,
            value,
            amount,
        } => {
            format!(
                "%{} = {:?} {} {:?}, {:?}",
                result.0,
                op,
                fmt_type(ty),
                value,
                amount
            )
        }
        Inst::Cmp {
            result,
            op,
            ty,
            lhs,
            rhs,
        } => {
            format!(
                "%{} = cmp_{:?} {} {:?}, {:?}",
                result.0,
                op,
                fmt_type(ty),
                lhs,
                rhs
            )
        }
        Inst::Neg { result, ty, value } => {
            format!("%{} = neg {} {:?}", result.0, fmt_type(ty), value)
        }
        Inst::BitNot { result, ty, value } => {
            format!("%{} = bitnot {} {:?}", result.0, fmt_type(ty), value)
        }
        Inst::LogNot { result, ty, value } => {
            format!("%{} = lognot {} {:?}", result.0, fmt_type(ty), value)
        }
        Inst::Alloca { result, ty } => {
            format!("%{} = alloca {}", result.0, fmt_type(ty))
        }
        Inst::Load { result, ty, ptr } => {
            format!("%{} = load {} {:?}", result.0, fmt_type(ty), ptr)
        }
        Inst::Store { ty, value, ptr } => {
            format!("store {} {:?}, {:?}", fmt_type(ty), value, ptr)
        }
        Inst::AddrOf { result, ty, local } => {
            format!("%{} = addr_of {} %{}", result.0, fmt_type(ty), local.0)
        }
        Inst::Gep {
            result,
            elem_ty,
            base,
            index,
        } => {
            format!(
                "%{} = gep {} {:?}, {:?}",
                result.0,
                fmt_type(elem_ty),
                base,
                index
            )
        }
        Inst::FieldAddr {
            result,
            struct_name,
            base,
            field_index,
        } => {
            format!(
                "%{} = field_addr {} {:?}, {}",
                result.0, struct_name, base, field_index
            )
        }
        Inst::Call {
            result,
            ret_ty,
            func_name,
            args,
        } => {
            format!(
                "%{} = call {} @{}({:?})",
                result.0,
                fmt_type(ret_ty),
                func_name,
                args
            )
        }
        Inst::CallVoid { func_name, args } => {
            format!("call @{}({:?})", func_name, args)
        }
        Inst::CallIndirect {
            result,
            ret_ty,
            fn_ptr,
            args,
        } => {
            format!(
                "%{} = call_indirect {} {:?}({:?})",
                result.0,
                fmt_type(ret_ty),
                fn_ptr,
                args
            )
        }
        Inst::Copy { dst, src } => {
            format!("%{} = copy {:?}", dst.0, src)
        }
        Inst::MemCopy { dst, src, size } => {
            format!("memcopy {:?}, {:?}, {}", dst, src, size)
        }
        Inst::InlineAsm { code } => format!("asm \"{}\"", code),
        Inst::Nop => "nop".to_string(),
        // Float operations
        Inst::F32Add { dst, lhs, rhs } => format!("%{} = f32_add {:?}, {:?}", dst.0, lhs, rhs),
        Inst::F32Sub { dst, lhs, rhs } => format!("%{} = f32_sub {:?}, {:?}", dst.0, lhs, rhs),
        Inst::F32Mul { dst, lhs, rhs } => format!("%{} = f32_mul {:?}, {:?}", dst.0, lhs, rhs),
        Inst::F32Div { dst, lhs, rhs } => format!("%{} = f32_div {:?}, {:?}", dst.0, lhs, rhs),
        Inst::F32Fmod { dst, lhs, rhs } => format!("%{} = f32_fmod {:?}, {:?}", dst.0, lhs, rhs),
        Inst::F32Neg { dst, src } => format!("%{} = f32_neg {:?}", dst.0, src),
        Inst::F32Abs { dst, src } => format!("%{} = f32_abs {:?}", dst.0, src),
        Inst::F32Eq { dst, lhs, rhs } => format!("%{} = f32_eq {:?}, {:?}", dst.0, lhs, rhs),
        Inst::F32Ne { dst, lhs, rhs } => format!("%{} = f32_ne {:?}, {:?}", dst.0, lhs, rhs),
        Inst::F32Lt { dst, lhs, rhs } => format!("%{} = f32_lt {:?}, {:?}", dst.0, lhs, rhs),
        Inst::F32Le { dst, lhs, rhs } => format!("%{} = f32_le {:?}, {:?}", dst.0, lhs, rhs),
        Inst::F32Gt { dst, lhs, rhs } => format!("%{} = f32_gt {:?}, {:?}", dst.0, lhs, rhs),
        Inst::F32Ge { dst, lhs, rhs } => format!("%{} = f32_ge {:?}, {:?}", dst.0, lhs, rhs),
        Inst::I32ToF32 { dst, src } => format!("%{} = i32_to_f32 {:?}", dst.0, src),
        Inst::F32ToI32 { dst, src } => format!("%{} = f32_to_i32 {:?}", dst.0, src),
        Inst::F32Sqrt { dst, src } => format!("%{} = f32_sqrt {:?}", dst.0, src),
        Inst::F32Floor { dst, src } => format!("%{} = f32_floor {:?}", dst.0, src),
        Inst::F32Ceil { dst, src } => format!("%{} = f32_ceil {:?}", dst.0, src),
        Inst::F32Round { dst, src } => format!("%{} = f32_round {:?}", dst.0, src),
    }
}

fn format_terminator(t: &Terminator) -> String {
    match t {
        Terminator::Ret { ty, value } => {
            format!("ret {} {:?}", fmt_type(ty), value)
        }
        Terminator::RetVoid => "ret void".to_string(),
        Terminator::Jump { target } => {
            format!("jump block{}", target.0)
        }
        Terminator::Branch {
            cond,
            then_block,
            else_block,
        } => {
            format!(
                "branch {:?}, block{}, block{}",
                cond, then_block.0, else_block.0
            )
        }
        Terminator::Switch {
            discr,
            cases,
            default,
        } => {
            let cases_str = cases
                .iter()
                .map(|(c, b)| format!("{:?} => block{}", c, b.0))
                .collect::<Vec<_>>()
                .join(", ");
            format!("switch {:?}, [{}], block{}", discr, cases_str, default.0)
        }
    }
}

fn fmt_type(t: &Type) -> String {
    match t {
        Type::Void => "void".to_string(),
        Type::I8 => "i8".to_string(),
        Type::U8 => "u8".to_string(),
        Type::I16 => "i16".to_string(),
        Type::U16 => "u16".to_string(),
        Type::I32 => "i32".to_string(),
        Type::U32 => "u32".to_string(),
        Type::F32 => "f32".to_string(),
        Type::Ptr(inner) => format!("ptr<{}>", fmt_type(inner)),
        Type::Array(inner, n) => format!("[{}; {}]", fmt_type(inner), n),
        Type::Struct(name) => name.clone(),
        Type::FnPtr { params, ret } => {
            let params_str = params.iter().map(fmt_type).collect::<Vec<_>>().join(", ");
            format!("fn({}) -> {}", params_str, fmt_type(ret))
        }
    }
}
