use rocket::FromForm;
use rocket::serde::Serialize;

#[derive(Serialize, FromForm)]
pub struct Client {
    id: u32,
    name: String,
    cpf: String,
}

impl Client {
    pub fn new(id: u32, name: String, cpf: String) -> Self {
        Self { id, name, cpf }
    }

    pub fn name(&self) -> &str { &self.name }

    pub fn cpf(&self) -> &str { &self.cpf }
}
