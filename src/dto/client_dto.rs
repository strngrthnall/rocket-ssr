use rocket::FromForm;

#[derive(FromForm, Debug)]
pub struct ClientDto {

    name: String,
    cpf: String,
}

impl ClientDto {
    pub fn new(name: String, cpf: String) -> Self {
        Self { name, cpf }
    }

    pub fn name(&self) -> &str { &self.name }

    pub fn cpf(&self) -> &str { &self.cpf }
}
