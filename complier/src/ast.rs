#[derive(Debug)]
#[allow(dead_code)]
pub struct CompUnit {
  pub func_def: FuncDef,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct FuncDef {
  pub func_type: FuncType,
  pub ident: String,
  pub block: Block,
}

#[derive(Debug)]
pub enum FuncType{
    Int,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Block {
    pub stmt: Stmt,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Stmt{
    pub num: i32,
}