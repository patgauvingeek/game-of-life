mod convolution;
use rand::distr::{Distribution, StandardUniform};
use rand::Rng;
use convolution::*;

use std::thread;
use std::time::Duration;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Cell
{
  #[default]
  Unpopulated,
  Populated
}

impl std::fmt::Display for Cell
{
  fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
    let symbol = match self {
      Self::Populated => "■",
      Self::Unpopulated => ".",
    };
    write!(f, "{}", symbol)
  }
}

impl Distribution<Cell> for StandardUniform
{
  fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Cell
  {
    // Use random_range (or gen_range in older rand versions)
    match rng.random_range(0..2) {
      0 => Cell::Populated,
      _ => Cell::Unpopulated,
    }
  }
}

fn main()
{
  // double buffering
  let mut world_1 = Matrix::<Cell, 20, 20>::new();
  let mut world_2 = Matrix::<Cell, 20, 20>::new();

  for r in 0..20
  {
    for c in 0..20
    {
      world_1.set(r, c, rand::random());
    }
  }
  let mut current = &mut world_1;
  let mut next = &mut world_2;

  println!("-");
  println!("=======");
  println!("{}", current);
  thread::sleep(Duration::from_millis(500));

  let mut dead = false;
  let mut i = 0;
  while !dead && i < 100
  {

    current.convolve_into(&mut next, |s|
    {
      let convert = |c: &Option<&Cell>| 
      {
        match c
        {
          Some(Cell::Populated) => 1,
          Some(Cell::Unpopulated) => 0,
          None => 0
        }
      };
      let current_state = &s.get(0, 0);
      let population_count = convert(&s.get(-1, -1)) +
                             convert(&s.get(-1, 0)) +
                             convert(&s.get(-1, 1)) +
                             convert(&s.get(0, -1)) +
                             convert(&s.get(0, 1)) +
                             convert(&s.get(1, -1)) +
                             convert(&s.get(1, 0)) +
                             convert(&s.get(1, 1));
      if population_count < 2
      {
        // under population
        Cell::Unpopulated
      }
      else if current_state == &Some(&Cell::Populated) && (population_count == 2 || population_count == 3)
      {
        // sustained
        Cell::Populated
      }
      else if population_count > 3
      {
        // over population
        Cell::Unpopulated
      }
      else if population_count == 3
      {
        Cell::Populated
      }
      else if current_state == &Some(&Cell::Populated)
      {
        Cell::Populated
      }
      else
      {
        Cell::Unpopulated
      }
    });

    dead = current == next;
    std::mem::swap(&mut current, &mut next);
    // render
    println!("{}", i);
    println!("=========");
    println!("{}", current);
    thread::sleep(Duration::from_millis(500));
    i += 1;
  }

}
