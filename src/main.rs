#![feature(generic_const_exprs)]
#![allow(incomplete_features)]
// 以上特性仅适用于 nightly Rust，并且用于启用 const 泛型表达式的支持

use core::num;
mod function_name_macro;
mod variable;
mod numbers_practice;
mod char_bool_unit;
mod statements_expressions;
mod function;
mod ownership;
mod complex_type;
mod controlflow;
mod patterns;
mod method_associated_methods;
mod generics_traits;
mod collects;
mod type_convert;
mod panic_result;
mod moudles;
mod comment_docs;
mod format_output;

/// 这是主函数
fn main()
{
    // variable::practice9();
    // numbers_practice::number_practice8();
    //尝试调用 moudles 中的函数
    // use moudles::format_internal_id; //错误:此函数只能在 moudles 内部访问
    numbers_practice::number_practice9_solution();
}

