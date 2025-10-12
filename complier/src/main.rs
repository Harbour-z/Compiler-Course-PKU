use koopa::back::KoopaGenerator;
use koopa::ir::builder::{BasicBlockBuilder, LocalInstBuilder, ValueBuilder};
use koopa::ir::{FunctionData, Program, Type};
use lalrpop_util::lalrpop_mod;
use std::env::args;
use std::fs::read_to_string;
use std::io::Result;
//use koopa::front;

mod ast;
// 引用lalrpop生成的解析器
// 模块名是sysy,和创建的sysy.lalrpop相关
lalrpop_mod!(sysy);

fn main() -> Result<()> {
    // 解析命令行参数
    let mut args = args();
    args.next();
    let _mode = args.next().unwrap();
    let input = args.next().unwrap();
    args.next();
    let output = args.next().unwrap();
    
    //读取输入文件
    let input = read_to_string(input)?;
    
    // 调用lalrpop生成的parser解析输入文件
    let ast = sysy::CompUnitParser::new().parse(&input).unwrap();
    // 调用Koopa框架的接口，将AST转换为Koopa IR(内存形式的)
    let mut ir_program = Program::new();
    let func = ir_program.new_func(FunctionData::new(format!("{}{}","@",ast.func_def.ident), vec![], Type::get_i32()));
    let ir_data = ir_program.func_mut(func);
    
    // entry basic block
    let entry = ir_data.dfg_mut().new_bb().basic_block(Some("%entry".into()));
    ir_data.layout_mut().bbs_mut().extend([entry]);
    //instructions in entry basic block
    let val = ir_data.dfg_mut().new_value().integer(ast.func_def.block.stmt.num);
    let ret = ir_data.dfg_mut().new_value().ret(Some(val));
    ir_data.layout_mut().bb_mut(entry).insts_mut().extend([ret]);
    
    // transfer into String
    let mut textgen = KoopaGenerator::new(Vec::new());
    textgen.generate_on(&ir_program).unwrap();
    let text_form_ir = std::str::from_utf8(&textgen.writer()).unwrap().to_string();
    //println!("{}", text_form_ir);
    // 写入output文件
    let _ = std::fs::write(&output, text_form_ir);
    Ok(())
}
