use std::fs::OpenOptions;
use std::io::Write;
use chrono::prelude::*;
use rdev::{listen, Event, EventType};
// use std::fs;
fn main() {
    println!("Listening for mouse movement...");

    if let Err(error) = listen(callback) {
        println!("Error: {:?}", error);
    }
}

struct Data{
    pub x:f64,
    pub y:f64
}

fn callback(event: Event) {
    let mut file=OpenOptions::new().create(true).append(true).open("events.txt").expect("failed to open file");
    match event.event_type {
        EventType::MouseMove { x, y } => {
            let data = Data{x,y};
            let local: DateTime<Local> = Local::now();
            writeln!(file, "At {} MouseMove -> x: {}, y: {}",local ,data.x, data.y).ok();
            println!("Mouse moved -> x: {}, y: {}", x, y);
        }
        EventType::KeyPress(x)=>{
            let local: DateTime<Local> = Local::now();
            writeln!(file, "At {} KeyPress -> {:?}",local,x).ok();
            println!("Key Pressed,{:?}",x);
        }
        _ => {}
    }
}