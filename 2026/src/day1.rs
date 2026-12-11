use std::collections::HashMap;

pub fn solve(input : String) {
  let lines = input.split_whitespace();

  // https://doc.rust-lang.org/std/collections/struct.HashMap.html
  let mut numbers: HashMap<u32, u32> = HashMap::new();

  for line in lines {
    println!("line: {}", line);
    // "and_modify" is cool
    let number: u32 = line.parse().unwrap();
    (numbers).entry(number).and_modify(|e| *e += 1).or_insert(1);
  }

  // https://stackoverflow.com/questions/34555837/sort-hashmap-data-by-value
  let mut sorted_values: Vec<_> = numbers.iter().collect();
  (*sorted_values).sort_by(|a, b| b.1.cmp(a.1));

  // "What do you get if you multiply together the three IDs which appear most often?"
  let most_often = sorted_values[0].0 * sorted_values[1].0 * sorted_values[2].0;
  println!("Part 1: {:?}", most_often);

  // "What do you get if you multiply together the three IDs which appear least often?"
  sorted_values.reverse();
  let least_often = sorted_values[0].0 * sorted_values[1].0 * sorted_values[2].0;
  println!("Part 2: {:?}", least_often);
}