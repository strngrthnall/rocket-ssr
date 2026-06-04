use crate::models::client::Client;

pub fn gen_client_list() ->Vec<Client> {
    vec![
        Client::new(1, String::from("Sheila"), String::from("12345678900")),
        Client::new(2, String::from("Lana"), String::from("23456789001")),
        Client::new(3, String::from("Lia"), String::from("34567890012"))
    ]
}

pub fn get_client_by_id(id: u32) -> Client {
    Client::new(id, "AAAAAAAAA".to_string(), "12345678900".to_string())
}

pub fn create_client(name: String, cpf: String) -> bool {
    println!("Nome: {}", name);
    println!("CPF: {}", cpf);

    true
}

pub fn remove_by_id(_id: u32) -> bool {
    true
}