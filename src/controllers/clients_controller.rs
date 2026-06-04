use rocket::{get, post, form::Form, response::{Flash, Redirect}, request::FlashMessage};
use rocket_dyn_templates::{context, Template};

use crate::services::client_services::{
    gen_client_list,  
    get_client_by_id, 
    create_client,
    remove_by_id
};
use crate::dto::client_dto::ClientDto;


#[get("/clients")]
pub fn index() -> Template {
    let clients = gen_client_list();
    Template::render("clients/index", context!{clients})
}

#[get("/clients/new")]
pub fn new(flash: Option<FlashMessage<'_>>) -> Template {
    Template::render("clients/new", context!{ error: error_flash(flash) })
}

#[post("/clients/create", data="<client_form>")]
pub fn create(client_form: Form<ClientDto>) -> Result<Redirect, Flash<Redirect>> {
    let client_dto = client_form.into_inner();
    println!("{:?}", client_dto);
    
    if create_client(client_dto.name().to_string(), client_dto.cpf().to_string()) {
        Ok(Redirect::to("/clients"))
    } else {
        Err(
            Flash::error(
                Redirect::to("/clients/create"), 
                "Erro ao cadastrar cliente"
            )
        )
    }

}

#[get("/clients/<id>/edit")]
pub fn edit(id: u32, flash: Option<FlashMessage<'_>>) -> Template {
    let client = get_client_by_id(id);
    Template::render("clients/edit", context!{
        client: &client,
        error: error_flash(flash) 
    })
}

#[get("/clients/<id>/remove")]
pub fn remove(id: u32) -> Result<Redirect, Flash<Redirect>> {
    if remove_by_id(id) {
        Ok(Redirect::to("/clients"))
    } else {
        Err(
            Flash::error(
                Redirect::to(format!("/clients/{}/remove", id)),
                "E"
            )
        )
    }
}

fn error_flash(flash: Option<FlashMessage<'_>>) -> String{
    let mut error = "".to_string();
    if let Some(msg) = flash {
        if msg.kind() == "error" {
            error = msg.message().to_string();
        }
    }

    error
}