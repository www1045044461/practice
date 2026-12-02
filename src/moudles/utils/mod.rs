mod format;

/// 把 format_internal_id 重新导出到 crate 可见范围
pub(in crate) use format::format_internal_id;

///  对外公开的函数，内部调用了 crate 可见的函数
pub fn greet(name:&str)->String
{
    //这里能调用format_internal_id,因为同时属于一个crate
    let id = format_internal_id(42);
    format!("Hello, {}! Your ID is {}", name, id)
}

