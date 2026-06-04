mod models;
mod services;
mod controllers;
mod dto;

use crate::controllers::*;

use rocket::{launch, routes, fs::{FileServer, relative}};
use rocket_dyn_templates::Template;


#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", routes![
        home_controller::index,

        clients_controller::index,
        clients_controller::new,
        clients_controller::create,
        clients_controller::edit,
        clients_controller::remove,

    ])
        .mount("/static", FileServer::from(relative!("static")))
        .attach(Template::fairing())
}
