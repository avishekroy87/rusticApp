fn main() {
   let person: (&str, u8, bool) = ("Alice", 30, true);
   let (name, age, _) = person;
   let age_show = person.1;


   let scores: [i32; 3] = [90, 85, 78];
   let zeros = [0; 5];
   let first = scores[0];
   greet("Tomas");
   let sum = check_sum(5, 10);
  

   println!("{name} ({age} / {age_show}) {zeros:?} {first} Sum: {sum}");
}

fn greet(name: &str) {
   println!("Hello, {name}!");
}

fn check_sum(a: i32, b: i32) -> i32 {
   a + b
}
