use std::mem;

/// Add one to the given value and return the value
///
/// # Examples
///
/// ```
/// let arg = 5;
/// //let answer = my_crate::add_one(arg);
/// let answer = doc_comments::add_one(arg);
/// assert_eq!(6, answer);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

/// Add two to the given value and return a new value
/// 
/// # Examples
///
/// ```
/// let arg = 5;
/// //let answer = my_crate::add_two(arg);
/// let answer = doc_comments::add_two(arg);
/// assert_eq!(7, answer);
/// ```
pub fn add_two(x: i32) -> i32 {
    x + 2
}


// in src/compute.rs

/// # Panics
/// The function panics if the second argument is zero.
/// ```rust,should_panic
/// // panics on division by zero
/// doc_comments::div(10, 0);
/// ```
pub fn div(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Divide-by-zero error");
    }
    a / b
}

// in src/compute.rs

/// ```
/// # fn try_main() -> Result<(), String> {
/// let res = doc_comments::try_div(10, 0)?;
/// # Ok(()) // returning from try_main
/// # }
/// # fn main() { 
/// #    try_main().unwrap();
/// # }
/// ```
/// 注意: 1.let res这行出现在cargo doc --open中;
///       2. 但是能出现在test中
/// 有时我们会想要隐藏文档，但是保留文档测试
pub fn try_div(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Divide-by-zero"))
    } else {
        Ok(a / b)
    }
}


/// 代码跳转
/// 1. Rust 为我们提供一个非常强大的特性：可以在文档注释中实现代码跳转。
/// 2. 还可以跳转到其他模块或结构体，例如 [`crate::MySpecialFormatter`]
/// Add one to the given value and return a [`Option`] type
pub fn add_three(x: i32) -> Option<i32> {
    Some(x + 3)
}

mod a {
    /// Add four to the given value and return a [`Option`] type
    /// [`crate::MySpecialFormatter`]
    pub fn add_four(x: i32) -> Option<i32> {
        Some(x + 4)
    }
}
struct MySpecialFormatter;


/// 文档属性:
///下面是很常用的 #[doc] 属性，该属性可以被 rustdoc 所使用。
/// | 属性 | 说明 |
/// |------|------|
/// | `#[doc(inline)]` |可以用于内联文档, 而不是链接到一个单独的页面。|
/// | `#[doc(no_inline)]` |用于防止链接到单独的页面或其它地方。|
/// | `#[doc(hidden)]` | 隐藏文档，但保留文档测试 |
/// | `#[doc(cfg(...))]` | 条件编译文档显示 |

#[doc(inline)]
pub use bar::Bar;

/// bar docs
mod bar {
    /// the docs for Bar
    pub struct Bar;
}

// Example from libcore/prelude
#[doc(no_inline)]
pub use crate::mem::drop;

// Example from the futures-rs library
#[doc(hidden)]
pub use self::a::*;


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
