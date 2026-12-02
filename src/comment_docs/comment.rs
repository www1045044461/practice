
/// 只使用注释让下面代码工作! 
fn comment_practice() {
    // todo!();
    // unimplemented!();
    assert_eq!(6, 5 /*+ 3 + 2*/ + 1 )
}


/// Add one to the given value and return the value
///
/// # Examples
///
/// ```
/// let arg = 5;
/// let answer = my_crate::add_one(arg);
///
/// assert_eq!(6, answer);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_comment_practice() {
        comment_practice();
    }
}