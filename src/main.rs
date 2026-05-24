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
    match event.event_type {
        EventType::MouseMove { x, y } => {
            let data = Data{x,y};
            std::fs::write("events.txt", format!("{},{}", data.x, data.y)).ok();
            println!("Mouse moved -> x: {}, y: {}", x, y);
        }
        EventType::KeyPress(x)=>{
            std::fs::write("events.txt", format!("{:?}",x)).ok();
            println!("Key Pressed,{:?}",x);
        }
        _ => {}
    }
}