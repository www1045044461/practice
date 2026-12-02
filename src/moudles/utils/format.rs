
/// 这个函数只能在 crate 内部使用
pub (in crate) fn format_internal_id(n:i32)->String
{
    format!("ID-{:04}", n)
}

/// 这个函数是一个辅助函数，用于打印调试信息
/// 外部可以调用
pub fn helper()
{
    println!("Helper function called");
}

/// 这个函数是一个私有的辅助函数，只能在本模块内使用
fn private_helper()
{
    println!("Private helper function called");
}