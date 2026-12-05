//! The `.bsc` portable Unit VM (`bs_runtime::unit_vm::UnitVm`) executes a
//! self-describing `ExecutableUnit`. This rebuild wires the previously
//! un-compiled scaffolding into the crate and verifies it runs real bytecode.

use std::collections::BTreeMap;

use bs_ir::executable::{Constant, ExecutableUnit, Function, FunctionMeta, Opcode, UnitHeader};
use bs_ir::value::Value;
use bs_runtime::unit_vm::{UiRenderNode, UnitVm, UnitVmHost};

#[derive(Debug, Default)]
struct TestHost {
    out: Vec<String>,
}

impl UnitVmHost for TestHost {
    fn print(&mut self, s: &str) {
        self.out.push(s.to_string());
    }
    fn println(&mut self, s: &str) {
        self.out.push(format!("{s}\n"));
    }
    fn read_state(&mut self, _name: &str) -> bs_diagnostics::BsResult<Value> {
        Ok(Value::UnitLit)
    }
    fn write_state(&mut self, _name: &str, _val: Value) -> bs_diagnostics::BsResult<()> {
        Ok(())
    }
    fn read_derived(&mut self, _name: &str) -> bs_diagnostics::BsResult<Value> {
        Ok(Value::UnitLit)
    }
    fn begin_transaction(&mut self) {}
    fn commit_transaction(&mut self) -> bs_diagnostics::BsResult<()> {
        Ok(())
    }
    fn rollback_transaction(&mut self) {}
    fn flush_effects(&mut self) -> bs_diagnostics::BsResult<()> {
        Ok(())
    }
    fn check_capability(&self, _cap: &str) -> bs_diagnostics::BsResult<()> {
        Ok(())
    }
    fn script_args(&self) -> &[String] {
        &[]
    }
    fn call_native(&mut self, _name: &str, _args: &[Value]) -> bs_diagnostics::BsResult<Value> {
        Ok(Value::UnitLit)
    }
    fn render_ui_node(&mut self, _node: &UiRenderNode) -> bs_diagnostics::BsResult<()> {
        Ok(())
    }
}

fn unit_with_code(code: Vec<u8>, constants: Vec<Constant>, strings: Vec<String>) -> ExecutableUnit {
    ExecutableUnit {
        header: UnitHeader {
            name: None,
            entry_point: None,
            source_hash: None,
            capability_grants: vec![],
        },
        strings,
        constants,
        types: vec![],
        functions: vec![Function {
            meta: FunctionMeta {
                name: 0,
                param_count: 0,
                local_count: 0,
                code_offset: 0,
                code_len: code.len() as u32,
                uses_capabilities: vec![],
                is_entry: true,
            },
            code,
        }],
        reactive: vec![],
        capabilities: vec![],
        ui_tree: vec![],
        debug: vec![],
        bundle: Default::default(),
    }
}

#[test]
fn executes_const_int_and_return() {
    // ConstInt +zigzag-less LEB128 42 ; Return
    let code = vec![Opcode::ConstInt as u8, 42, Opcode::Return as u8];
    let unit = unit_with_code(code, vec![], vec!["main".to_string()]);
    let mut vm = UnitVm::new(&unit, TestHost::default());
    let res = vm.run_entry().expect("run");
    assert_eq!(res.last_value, Value::Int(42));
    assert!(res.instructions_executed >= 2);
}

#[test]
fn executes_addition() {
    let code = vec![
        Opcode::ConstInt as u8,
        40,
        Opcode::ConstInt as u8,
        2,
        Opcode::Add as u8,
        Opcode::Return as u8,
    ];
    let unit = unit_with_code(code, vec![], vec!["main".to_string()]);
    let mut vm = UnitVm::new(&unit, TestHost::default());
    let res = vm.run_entry().expect("run");
    assert_eq!(res.last_value, Value::Int(42));
}

#[test]
fn portable_unit_roundtrip_then_execute() {
    // Serialize a `.bsc` unit, read it back, and execute it on the Unit VM.
    let code = vec![Opcode::ConstInt as u8, 7, Opcode::Return as u8];
    let unit = unit_with_code(code, vec![Constant::Int(-9)], vec!["main".to_string()]);
    let bytes = bs_ir::executable::write_unit(&unit).unwrap();
    let loaded = bs_ir::executable::read_unit(&bytes).unwrap();
    assert_eq!(loaded.functions[0].code, unit.functions[0].code);
    let mut vm = UnitVm::new(&loaded, TestHost::default());
    let res = vm.run_entry().expect("run");
    assert_eq!(res.last_value, Value::Int(7));
}

// silence unused in some configs
#[allow(dead_code)]
fn _unused(_: BTreeMap<String, Value>) {}
