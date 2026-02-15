use anyhow::Result;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

mod convolution;
use rand::distr::{Distribution, StandardUniform};
use rand::Rng;
use convolution::*;

use std::time::{Duration, Instant};


struct App<'app> {
  window: Option<Window>,
  // double buffering
  next_tick: Instant,
  current: &'app mut Matrix::<Cell, 20, 20>,
  next: &'app mut Matrix::<Cell, 20, 20>
}

impl<'app> App<'app>
{
  fn new(frame1: &'app mut Matrix<Cell, 20, 20>, frame2: &'app mut Matrix<Cell, 20, 20>) -> Self
  {
    Self
    {
      window: Default::default(),
      next_tick: Instant::now(),
      current: frame1,
      next: frame2
    }
  }
}

impl<'app> ApplicationHandler for App<'app>
{
  fn resumed(&mut self, event_loop: &ActiveEventLoop) {
      self.window = Some(event_loop.create_window(Window::default_attributes()).unwrap());
  }

  fn about_to_wait(&mut self, event_loop: &ActiveEventLoop)
  {
    let now = Instant::now();
    
    if now >= self.next_tick
    {
      // 1. Perform your periodic task here
      self.current.convolve_into(&mut self.next, |s|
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
      std::mem::swap(&mut self.current, &mut self.next);
      self.next_tick = now + Duration::from_millis(500);
    }
    event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_tick));
  }

  fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent)
  {
    match event {
      WindowEvent::CloseRequested => {
        println!("The close button was pressed; stopping");
        event_loop.exit();
      },
      WindowEvent::RedrawRequested => {
        // Redraw the application.
        //
        // It's preferable for applications that do not render continuously to render in
        // this event rather than in AboutToWait, since rendering in here allows
        // the program to gracefully handle redraws requested by the OS.

        // Draw.

        // Queue a RedrawRequested event.
        //
        // You only need to call this if you've determined that you need to redraw in
        // applications which do not always need to. Applications that redraw continuously
        // can render here instead.
        self.window.as_ref().unwrap().request_redraw();
      }
      _ => (),
    }
  }
}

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

fn main() -> Result<()>
{
  pretty_env_logger::init();
  
  let event_loop = EventLoop::new()?;
  // ControlFlow::Poll continuously runs the event loop, even if the OS hasn't
  // dispatched any events. This is ideal for games and similar applications.
  event_loop.set_control_flow(ControlFlow::Poll);
  // ControlFlow::Wait pauses the event loop if no events are available to process.
  // This is ideal for non-game applications that only update in response to user
  // input, and uses significantly less power/CPU time than ControlFlow::Poll.
  event_loop.set_control_flow(ControlFlow::Wait);

  // init world
  let mut world_1 = Matrix::<Cell, 20, 20>::default();
  for r in 0..20
  {
    for c in 0..20
    {
      world_1.set(r, c, rand::random());
    }
  }
  let mut world_2 = Matrix::<Cell, 20, 20>::default();

  let mut app = App::new(&mut world_1, &mut world_2);
  event_loop.run_app(&mut app)?;

  Ok(())
}
