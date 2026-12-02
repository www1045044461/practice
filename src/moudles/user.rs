use crate::moudles::utils::format_internal_id;

pub struct User {
    pub name: String,
}

impl User {
    pub fn new(name: String) -> Self {
        let id = format_internal_id(42);
        Self { name }
    }

    pub fn tagged_id(&self,n:i32)->String{
        ///跨模块访问
        format!("{}-{}", self.name, format_internal_id(n))
    }
}