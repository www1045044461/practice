
//# 
//! 1. 通过位置参数控制输出
//! 2. 命名参数规则:
//!    - 命名参数必须放在非命名参数之后,并且从0开始递增
//!    - 使用 `name=value` 的形式传递
//!    - 在格式字符串中使用 `{name}` 来引用命名参数
//! 3. 默认情况下，通过空格来填充字符串
//!    - 可以通过指定宽度来控制填充的空格数量,格式为 `{:width$}` `{:1$}`等
//!    - 可以通过 `<` 或 `>` 或者 `^` 来控制左对齐或右对齐或居中对齐
//!    - 可以通过指定填充字符来控制填充的内容,格式为 `{:*<5}` `{:&>5}` 等
//!    - :+ 可以在数字前显示正负号
//!    - :0 可以在数字前使用0填充
//! 4. 字符串精度
//!    - 可以通过指定精度来控制字符串的最大显示长度,格式为 `{:.precision$}` `{:.1$}`等
//!    - 例子:
//!      ```rust
//!      let s = "Hello, world!";
//!      println!("{1:.0$}", s, 5); // => Hello
//!      // 长度由第二个参数指定,这里是5
//!      println!("{1:.0$}", s, 8); // => Hello, w
//!      // 长度由第二个参数指定,这里是8
//!      ```
//! 5. 数字格式化
//!    - 可以通过不同的格式化选项，将数字以二进制、八进制、十六进制等形式输出
//!    - 可以通过指定宽度和填充字符来控制数字的显示
//!    - 可以通过 `:0` 来使用0填充
//!    - #b 表示二进制, #o 表示八进制, #x 表示十六进制, #X 表示大写十六进制
//! 
//! 6. 从环境中获取值并在格式化中使用
//!    - 可以通过从环境中获取的变量来进行格式化输出, 例子:
//!      ```rust
//!      let person = get_person();
//!      println!("Hello, {person}!");
//!      let (width, precision) = get_format();
//!      let score = 99.12;
//!      println!("{score:.precision$}"); //precision由环境变量precision指定
//!      ```
//!    - 例如，可以通过函数返回值或者元组解构来获取宽度和精度等参数
//!    - 在格式字符串中使用 `{variable}` 来引用环境中的变量
//! 7. 科学计数法
//!    - 可以通过 `:e` 或 `:E` 来将数字以科学计数法的形式输出
//!    - 例如:
//!      ```rust
//!      let v = 1000000000;
//!      println!("{:e}", v); // => 1e9
//!      println!("{:E}", v); // => 1E9
//!      ```
//! 8. 指针地址
//!    - 可以通过 `:p` 来输出指针地址
//!    - 例如:
//!      ```rust
//!      let v = vec![1, 2, 3];
//!      println!("{:p}", v.as_ptr()); // => 0x600002324050
//!      ```

pub fn named_arguments() {
    println!("{argument}", argument = "test"); // => "test"

    /* 填空 */
    assert_eq!(format!("{name}{}", 1, name=2), "21");
    assert_eq!(format!("{a} {c} {b}",a = "a", b = 'b', c = 3 ), "a 3 b");
    
    /* 修复错误 */
    // 具名参数必须放在其它参数后面
    // println!("{abc} {1}", abc = "def", 2); //错误使用
    println!("{abc} {0}",2, abc = "def"); // 正确使用非命名从0开始
    println!("Success!")
}

/// 字符串对齐
/// 通过指定宽度，可以控制字符串的对齐方式和填充字符
pub fn string_alignment() {
    // 下面两个都是通过 5 个空格来填充
    println!("Hello {:5}!", "x"); // =>  "Hello x    !"  
    println!("Hello {:1$}!", "x", 5); // =>  "Hello x    !"

    /* 填空 */ 
    assert_eq!(format!("Hello {:1$}!", "x", 5), "Hello x    !");
    assert_eq!(format!("Hello {:width$}!", "x", width = 5), "Hello x    !");

    println!("Success!")
}

/// 左对齐, 右对齐, 使用指定的字符填充
/// 通过指定宽度和对齐方式，可以控制字符串的对齐和填充字符
fn string_alignment_with_fill() {
    // 左对齐
    println!("Hello {:<5}!", "x"); // => Hello x    !
    // 右对齐
    assert_eq!(format!("Hello {:>5}!", "x"), "Hello     x!");
    // 居中对齐
    assert_eq!(format!("Hello {:^5}!", "x"), "Hello   x  !");
    // 左对齐，并使用 `&` 填充
    assert_eq!(format!("Hello {:&<5}!", "x"), "Hello x&&&&!");
    assert_eq!(format!("Hello {:&>5}!", "x"), "Hello &&&&x!");

    println!("Success!")
}


/// 使用 0 填充数字
fn use_zero_fill() {
    println!("Hello {:5}!", 5); // => Hello     5!
    println!("Hello {:+}!", 5); // =>  Hello +5!
    println!("Hello {:05}!", 5); // => Hello 00005!
    println!("Hello {:05}!", -5); // => Hello -0005!

    /* 填空 */
    assert!(format!("{number:0>width$}", number=1, width=6) == "000001");
    
    println!("Success!")
}

/// 控制浮点数精度
fn float_formatting() {
    let v = 3.1415926;

    println!("{:.1$}", v, 4); // same as {:.4} => 3.1416 
    assert_eq!(format!("{:.2}", v), "3.14");  // 保留两位小数
    assert_eq!(format!("{:+.2}", v), "+3.14"); // 保留两位小数，并显示正负号
    assert_eq!(format!("{:.0}", v), "3"); // 保留零位小数

    println!("Success!")
}

/// 控制字符串精度
/// 通过指定精度，可以控制字符串的最大显示长度
fn string_precision() {
    let s = "Hello, world!";

    println!("{0:.5}", s); // => Hello 控制显示的最大长度为5

    // assert_eq!(format!("Hello __!", 3, "abcdefg"), "Hello abc!");
    assert_eq!(format!("Hello {1:.0$}!",3, "abcdefg"), "Hello abc!"); 
    // 控制字符串的最大显示长度为3(通过位置参数指定精度)
    // 通过位置参数指定精度，控制字符串的最大显示长度

    println!("Success!")
}

/// 数字格式化
/// 通过不同的格式化选项，可以将数字以二进制、八进制、十六进制等形式输出，并控制填充和宽度
fn number_formatting() {
    assert_eq!(format!("{:#b}", 27), "0b11011");
    assert_eq!(format!("{:#o}", 27), "0o33");
    assert_eq!(format!("{:#x}", 27), "0x1b");
    assert_eq!(format!("{:#X}", 27), "0x1B");

    println!("{:x}!", 27); // 没有前缀的十六进制 => 1b
    println!("{:#010b}", 27); // 使用 0 来填充二进制，宽度为 10 => 0b00011011

    println!("Success!")
}

fn get_person() -> String {
    String::from("sunface")
}

fn get_format() -> (usize, usize) {
    (4, 1)
}


/// 从环境中获取值并在格式化中使用
fn capture_value_from_env() {
    let person = get_person();
    println!("Hello, {person}!");

    let (width, precision) = get_format();
    let scores = [("sunface", 99.12), ("jack", 60.34)];
    /* 让下面的代码输出:
    sunface: 99.1
    jack: 60.3
    */
    for (name, score) in scores {
        println!("{name}: {score:.precision$}"); //正确
        println!("{name}: {:.1$}",score, precision);  //同语义实现
    }
}

fn example1() {
    // 指数
    println!("{:2e}", 1000000000); // => 1e9
    println!("{:2E}", 1000000000); // => 1E9

    // 指针地址
    let v= vec![1, 2, 3];
    println!("{:p}", v.as_ptr()); // => 0x600002324050

    // 转义
    println!("Hello {{}}"); // => Hello {}
}

#[cfg(test)]
mod tests {
    /// 通过位置参数控制输出
    /// 例如: "{0}, this is {1}. {1}, this is {0}" 会根据位置参数替换对应的值
    #[test]
    fn it_works() {
        /* 填空 */
        println!("{0}, this is {1}. {1}, this is {0}", "Alice", "Bob"); 
        assert_eq!(format!("{1}{0}", 1, 2), "21");
        assert_eq!(format!("{1}{0}{0}{1}", 1, 2), "2112");
        println!("Success!");
    }

    #[test]
    fn named_arguments_test() {
        use crate::format_output::named_arguments;
        named_arguments();
    }

    #[test]
    fn string_alignment_test() {
        use crate::format_output::string_alignment;
        string_alignment();
    }
    
    #[test]
    fn string_alignment_with_fill_test() {
        use crate::format_output::string_alignment_with_fill;
        string_alignment_with_fill();
    }
    #[test]
    fn use_zero_fill_test() {
        use crate::format_output::use_zero_fill;
        use_zero_fill();
    }
    
    #[test]
    fn float_formatting_test() {
        use crate::format_output::float_formatting;
        float_formatting();
    }
    
    #[test]
    fn string_precision_test() {
        use crate::format_output::string_precision;
        string_precision();
    }

    #[test]
    fn number_formatting_test() {
        use crate::format_output::number_formatting;
        number_formatting();
    }

    #[test]
    fn capture_value_from_env_test() {
        use crate::format_output::capture_value_from_env;
        capture_value_from_env();
    }

    #[test]
    fn example1_test() {
        use crate::format_output::example1;
        example1();
    }
}
