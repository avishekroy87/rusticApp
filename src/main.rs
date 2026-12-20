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

   let number = 6;

   if number % 4 == 0 {
      println!("number is divisible by 4");
   } else if number % 3 == 0 {
      println!("number is divisible by 3");
   } else if number % 2 == 0 {
      println!("number is divisible by 2");
   } else {
      println!("number is not divisible by 4, 3, or 2");
   }
}

fn greet(name: &str) {
   println!("Hello, {name}!");
}

fn check_sum(a: i32, b: i32) -> i32 {
   a + b
}
