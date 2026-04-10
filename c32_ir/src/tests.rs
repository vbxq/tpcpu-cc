//! Minimal tests for the C32 IR structures.

use super::*;

#[test]
fn test_type_sizes() {
    assert_eq!(Type::Void.size(), 0);
    assert_eq!(Type::I8.size(), 1);
    assert_eq!(Type::U8.size(), 1);
    assert_eq!(Type::I16.size(), 2);
    assert_eq!(Type::U16.size(), 2);
    assert_eq!(Type::I32.size(), 4);
    assert_eq!(Type::U32.size(), 4);
    assert_eq!(Type::Ptr(Box::new(Type::I8)).size(), 4);
    assert_eq!(
        Type::FnPtr {
            params: vec![],
            ret: Box::new(Type::Void)
        }
        .size(),
        4
    );
    assert_eq!(Type::Array(Box::new(Type::I32), 10).size(), 40);
    assert_eq!(Type::Struct("Point".into()).size(), 0); // unresolved
}

#[test]
fn test_type_predicates() {
    assert!(Type::I32.is_integer());
    assert!(Type::U8.is_integer());
    assert!(!Type::Ptr(Box::new(Type::I32)).is_integer());
    assert!(Type::I8.is_signed());
    assert!(!Type::U8.is_signed());
    assert!(Type::Ptr(Box::new(Type::Void)).is_pointer());
    assert!(Type::FnPtr {
        params: vec![Type::I32],
        ret: Box::new(Type::I32)
    }
    .is_pointer());

    // is_unsigned tests
    assert!(Type::U8.is_unsigned());
    assert!(Type::U16.is_unsigned());
    assert!(Type::U32.is_unsigned());
    assert!(Type::Ptr(Box::new(Type::I32)).is_unsigned());
    assert!(!Type::I8.is_unsigned());
    assert!(!Type::I16.is_unsigned());
    assert!(!Type::I32.is_unsigned());
    assert!(!Type::Void.is_unsigned());
}

#[test]
fn test_use_unsigned_op() {
    use c32_ir_base::{use_unsigned_op, use_unsigned_unary};
    // signed op signed = signed
    assert!(!use_unsigned_op(&Type::I32, &Type::I32));
    // unsigned op signed = unsigned
    assert!(use_unsigned_op(&Type::U32, &Type::I32));
    // signed op unsigned = unsigned
    assert!(use_unsigned_op(&Type::I32, &Type::U32));
    // pointer op signed = unsigned (pointers are unsigned)
    assert!(use_unsigned_op(&Type::Ptr(Box::new(Type::I32)), &Type::I32));
    // narrow types
    assert!(use_unsigned_op(&Type::U8, &Type::I32));
    assert!(!use_unsigned_op(&Type::I8, &Type::I16));
    // unary
    assert!(use_unsigned_unary(&Type::U32));
    assert!(!use_unsigned_unary(&Type::I32));
}

#[test]
fn test_create_function_with_locals() {
    let mut func = Function::new(FuncId(0), "add".to_string(), Type::I32);
    let a = func.add_param(Type::I32, Some("a".to_string()));
    let b = func.add_param(Type::I32, Some("b".to_string()));
    let tmp = func.add_local(Type::I32, Some("tmp".to_string()));

    assert_eq!(a, LocalId(0));
    assert_eq!(b, LocalId(1));
    assert_eq!(tmp, LocalId(2));
    assert_eq!(func.params.len(), 2);
    assert_eq!(func.locals.len(), 3);
}

#[test]
fn test_create_block_with_instructions() {
    let mut func = Function::new(FuncId(0), "add".to_string(), Type::I32);
    let a = func.add_param(Type::I32, Some("a".to_string()));
    let b = func.add_param(Type::I32, Some("b".to_string()));
    let result = func.add_local(Type::I32, Some("result".to_string()));
    let entry = func.add_block(Terminator::RetVoid); // placeholder
    func.blocks[entry.0 as usize].push(Inst::BinOp {
        result,
        op: BinOp::Add,
        ty: Type::I32,
        lhs: Value::Local(a),
        rhs: Value::Local(b),
    });
    func.blocks[entry.0 as usize].terminator = Terminator::Ret {
        ty: Type::I32,
        value: Value::Local(result),
    };

    assert_eq!(func.blocks.len(), 1);
    assert_eq!(func.blocks[0].insts.len(), 1);
}

#[test]
fn test_load_store_instruction() {
    let mut func = Function::new(FuncId(0), "swap".to_string(), Type::Void);
    let ptr_a = func.add_param(Type::Ptr(Box::new(Type::I32)), Some("a".to_string()));
    let ptr_b = func.add_param(Type::Ptr(Box::new(Type::I32)), Some("b".to_string()));
    let tmp = func.add_local(Type::I32, Some("tmp".to_string()));

    let _entry = func.add_block(Terminator::RetVoid);

    // tmp = load i32 ptr a
    func.blocks[0].push(Inst::Load {
        result: tmp,
        ty: Type::I32,
        ptr: Value::Local(ptr_a),
    });

    // store i32 (load b), ptr a
    let val_b = func.add_local(Type::I32, None);
    func.blocks[0].push(Inst::Load {
        result: val_b,
        ty: Type::I32,
        ptr: Value::Local(ptr_b),
    });
    func.blocks[0].push(Inst::Store {
        ty: Type::I32,
        value: Value::Local(val_b),
        ptr: Value::Local(ptr_a),
    });

    // store i32 tmp, ptr b
    func.blocks[0].push(Inst::Store {
        ty: Type::I32,
        value: Value::Local(tmp),
        ptr: Value::Local(ptr_b),
    });

    func.blocks[0].terminator = Terminator::RetVoid;

    assert_eq!(func.blocks[0].insts.len(), 4);
}

#[test]
fn test_comparison_produces_value() {
    let mut func = Function::new(FuncId(0), "max".to_string(), Type::I32);
    let a = func.add_param(Type::I32, Some("a".to_string()));
    let b = func.add_param(Type::I32, Some("b".to_string()));
    let cmp_result = func.add_local(Type::I32, None);
    let entry = func.add_block(Terminator::RetVoid);
    let then_block = func.add_block(Terminator::Ret {
        ty: Type::I32,
        value: Value::Local(a),
    });
    let else_block = func.add_block(Terminator::Ret {
        ty: Type::I32,
        value: Value::Local(b),
    });

    // Fill entry block: cmp then branch
    func.blocks[entry.0 as usize].push(Inst::Cmp {
        result: cmp_result,
        op: CmpOp::Sgt,
        ty: Type::I32,
        lhs: Value::Local(a),
        rhs: Value::Local(b),
    });
    func.blocks[entry.0 as usize].terminator = Terminator::Branch {
        cond: Value::Local(cmp_result),
        then_block,
        else_block,
    };

    assert_eq!(func.blocks.len(), 3);
    assert_eq!(entry, BlockId(0));
    assert_eq!(func.blocks[0].insts.len(), 1);
    assert!(matches!(
        func.blocks[0].terminator,
        Terminator::Branch { .. }
    ));
}

#[test]
fn test_minimal_program() {
    let mut prog = Program::new();

    prog.add_global(Global {
        id: GlobalId(0),
        name: "str_hello".to_string(),
        ty: Type::Array(Box::new(Type::U8), 6),
        init: GlobalInit::Const(Const::Bytes(b"Hello\0".to_vec())),
        is_const: true,
    });

    prog.add_global(Global {
        id: GlobalId(1),
        name: "hello".to_string(),
        ty: Type::Ptr(Box::new(Type::U8)),
        init: GlobalInit::Const(Const::GlobalRef("str_hello".to_string())),
        is_const: true,
    });

    prog.add_struct(StructDef {
        name: "Point".to_string(),
        fields: vec![
            StructField {
                name: "x".to_string(),
                ty: Type::I32,
                offset: 0,
            },
            StructField {
                name: "y".to_string(),
                ty: Type::I32,
                offset: 4,
            },
        ],
        size: 8,
        align: 4,
        is_union: false,
    });

    let mut func = Function::new(FuncId(0), "point_sum".to_string(), Type::I32);
    let p = func.add_param(
        Type::Ptr(Box::new(Type::Struct("Point".to_string()))),
        Some("p".to_string()),
    );
    let x_ptr = func.add_local(Type::Ptr(Box::new(Type::I32)), None);
    let x_val = func.add_local(Type::I32, None);
    let y_ptr = func.add_local(Type::Ptr(Box::new(Type::I32)), None);
    let y_val = func.add_local(Type::I32, None);
    let sum = func.add_local(Type::I32, None);

    let _entry = func.add_block(Terminator::RetVoid);
    func.blocks[0].push(Inst::FieldAddr {
        result: x_ptr,
        struct_name: "Point".to_string(),
        base: Value::Local(p),
        field_index: 0,
    });
    func.blocks[0].push(Inst::Load {
        result: x_val,
        ty: Type::I32,
        ptr: Value::Local(x_ptr),
    });
    func.blocks[0].push(Inst::FieldAddr {
        result: y_ptr,
        struct_name: "Point".to_string(),
        base: Value::Local(p),
        field_index: 1,
    });
    func.blocks[0].push(Inst::Load {
        result: y_val,
        ty: Type::I32,
        ptr: Value::Local(y_ptr),
    });
    func.blocks[0].push(Inst::BinOp {
        result: sum,
        op: BinOp::Add,
        ty: Type::I32,
        lhs: Value::Local(x_val),
        rhs: Value::Local(y_val),
    });
    func.blocks[0].terminator = Terminator::Ret {
        ty: Type::I32,
        value: Value::Local(sum),
    };

    prog.add_function(func);

    assert_eq!(prog.globals.len(), 2);
    assert_eq!(prog.structs.len(), 1);
    assert_eq!(prog.functions.len(), 1);

    let point = prog.find_struct("Point").unwrap();
    assert_eq!(point.size, 8);
    assert_eq!(point.fields[0].offset, 0);
    assert_eq!(point.fields[1].offset, 4);
}
