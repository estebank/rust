include!("auxiliary/issue-21146-inc.rs"); //~ ERROR: non-item macro in item position
fn main() {}

//~? ERROR expected one of `!` or `::`, found `<eof>`
