use core::fmt;
use core::fmt::Write;
use crate::sbi_interact::sbi_call;

struct Stdout;
impl Write for Stdout {
   fn write_str(&mut self, s: &str) -> fmt::Result {
      s.bytes().for_each(|c| {
         console_putchar(c as usize);
      });
      Ok(())
   }
}
pub fn print(args: fmt::Arguments) {
   Stdout.write_fmt(args).unwrap();
}
pub fn console_putchar(c: usize) {
   sbi_call(1, 0,c, 0, 0);
}

#[macro_export]
macro_rules! print {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!($fmt $(, $($arg)+)?));
    }
}

#[macro_export]
macro_rules! println {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!(concat!($fmt, "\n") $(, $($arg)+)?));
    }
}