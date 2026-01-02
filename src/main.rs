#[macro_use]
extern crate rocket;
use rocket::fs::{FileServer, relative};
use rocket::{Build, Rocket};

#[get("/hello/<name>")]
fn hello(name: &str) -> String {
    format!("Hello, {}!", name)
}

#[launch]
fn rocket() -> Rocket<Build> {
    rocket::build()
        .mount("/", routes![hello])
        .mount("/static", FileServer::from(relative!("static")))
}
