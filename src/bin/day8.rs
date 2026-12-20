#![allow(dead_code)]
#![allow(unused_variables)]

fn extend_password_base(pass_base: &mut String, i: usize) {
    let snippet: &str = &pass_base[i..(i + i + 1)];
    let reversed_snippet = snippet.chars().rev().collect::<String>();
    pass_base.push_str(&reversed_snippet);
}

fn main() {
    let seed = "krtmwjgn";
    let password_start: u64 = 1268 - 1;
    let password_length: u64 = 16;
    let addition: u64 = 100000000000000;
    let password_start = password_start + addition;

    let mut i = 0;
    let mut password_base = seed.to_string();
    // while password_base.len() < password_start + password_length {
    //     extend_password_base(&mut password_base, i);
    //     i += 1;
    // }
    //
    // println!(
    //     "{}",
    //     &password_base[password_start..(password_start + password_length)]
    // );
}
