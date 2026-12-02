mod user;
mod utils;

pub use user::User;
pub use utils::greet; //对外 只暴露 greet 函数


#[cfg(test)]
mod tests {
    use crate::moudles::utils::format_internal_id; 

    #[test]
    fn it_works() {
        assert_eq!(format_internal_id(1), "internal-1");
    }
}