.section .text.entry # 开辟一个字段，以便链接在ELF开头
.globl _start # 把符号公开，下同
_start:
    la sp, boot_stack_top # 设定栈底指针
    call main # 调用Rust函数

.section .bss.stack
.space 4096 * 16      # 预留 64KB 的空间
.globl boot_stack_top
boot_stack_top:           # 这里的标签就是“定义”
