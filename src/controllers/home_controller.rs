use rocket::get;
use rocket_dyn_templates::{context, Template};
use crate::services::client_services::gen_client_list;

#[get("/")]
pub fn index() -> Template{
    let clientes = gen_client_list();
    Template::render("home/index", context!{clientes})
}