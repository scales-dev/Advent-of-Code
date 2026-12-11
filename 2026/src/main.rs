use std::{env, fs};
use std::path::{Path, PathBuf};

// https://www.sheshbabu.com/posts/rust-module-system/
mod day1;

fn main() {
  println!("Thank you for checking out my Advent of Code 2026 answers!");

  // https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html
  let args: Vec<String> = env::args().collect();
  if args.len() <= 2 {
    println!("Usage: cargo run -- [input folder] [day]");
    println!("Where the input folder contains files named \"1.txt\", \"2.txt\", etc.");
    return;
  }

  // https://stackoverflow.com/questions/27043268/convert-a-string-to-int
  let day: i32 = args[2].parse().unwrap();
  println!("Attempting to solve day {}", day);

  // https://doc.rust-lang.org/std/path/struct.Path.html
  let path: PathBuf = Path::new(&args[1]).join(args[2].clone() + ".txt");
  if !path.exists() {
    println!("Wrong path to inputs, sorry :pensive:.");
    return;
  }

  // https://doc.rust-lang.org/book/ch12-02-reading-a-file.html
  let contents: String = fs::read_to_string(path)
    .expect("Failed to read file :pensive:");

  // https://www.geeksforgeeks.org/rust/rust-switch-case/
  match day {
    1 => {
      day1::solve(contents);
    }
    _ => {
      println!("Not a valid day! grow up.");
    }
  }
}