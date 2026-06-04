# 🚀 Rocket SSR - Estudo de Rust Backend

Este projeto é uma aplicação de **Server-Side Rendering (SSR)** desenvolvida exclusivamente para fins de estudo da linguagem **Rust** no desenvolvimento de back-end. A aplicação utiliza o framework **Rocket** e o motor de templates **Tera**.

---

## 🎯 Objetivo do Projeto

O foco principal deste repositório é explorar como construir aplicações web robustas e performáticas com Rust, focando em:
- Roteamento e tratamento de requisições com Rocket.
- Renderização de templates dinâmicos no servidor com Tera.
- Estruturação de um projeto Rust seguindo padrões como Controllers, Services, DTOs e Models.
- Manipulação de dados e formulários.

> **Nota:** Este projeto **não contempla conexão com banco de dados**; o foco é estritamente a arquitetura SSR, o fluxo de dados em memória e o funcionamento do framework Rocket. A persistência em banco de dados será abordada em um repositório dedicado.

---

## ⚙️ Funcionamento e Fluxos do Rocket

O Rocket utiliza um sistema de **Handlers** e **Data Guards** para gerenciar o ciclo de vida das requisições de forma segura e tipada.

### 1. Ciclo de Requisição (Request Flow)
1. **Request:** O cliente solicita uma URL (ex: `/clients`).
2. **Routing:** O Rocket mapeia a URL para uma função (Handler) dentro de um `Controller`.
3. **Processing:** O Handler invoca a camada de `Service` para buscar ou processar dados (usando `Models` e `DTOs`).
4. **Rendering:** O Controller utiliza a macro `context!` para passar dados ao motor **Tera**, que renderiza o arquivo `.tera` correspondente.
5. **Response:** O Rocket retorna o HTML final com status code apropriado.

### 2. Integração com Métodos HTTP
A integração entre o protocolo HTTP e o código Rust é feita através de atributos (macros):

- **`#[get("/path")]`**: Define rotas de leitura. No projeto, é usado para exibir a Home, a lista de clientes e o formulário de cadastro.
- **`#[post("/path", data="<form>")]`**: Define rotas de envio. No cadastro de clientes, o Rocket captura o corpo da requisição e o converte automaticamente para uma struct `ClientDto`, validando os dados antes mesmo de entrar na lógica da função.

---

## 🛠️ Tecnologias Utilizadas

- **[Rust](https://www.rust-lang.org/):** Linguagem de programação focada em segurança e performance.
- **[Rocket (v0.5)](https://rocket.rs/):** Framework web que prioriza tipagem forte e produtividade.
- **[Tera](https://keats.github.io/tera/):** Motor de templates inspirado no Jinja2.
- **[Serde](https://serde.rs/):** Framework para serialização e desserialização de dados.
- **[Bootstrap 5](https://getbootstrap.com/):** Framework CSS para interface visual.

---

## 📂 Estrutura do Projeto

```text
rocket-ssr/
├── src/
│   ├── main.rs                 # Inicialização e montagem das rotas
│   ├── controllers/            # Handlers que recebem as requisições HTTP
│   ├── services/               # Camada de lógica de negócio e manipulação de dados
│   ├── models/                 # Definição das estruturas de dados do domínio
│   ├── dto/                    # Objetos de transferência para dados de formulários
├── templates/                  # Arquivos .tera (Templates HTML)
├── static/                     # Ativos estáticos (CSS, JS)
├── Rocket.toml                 # Configurações do ambiente Rocket
└── Cargo.toml                  # Gerenciamento de dependências
```

---

## 🚀 Como Executar o Projeto

1. Clone o repositório.
2. Certifique-se de ter o [Rust](https://www.rust-lang.org/tools/install) instalado.
3. Execute:
   ```bash
   cargo run
   ```
4. Acesse: `http://localhost:8000`

---

## 📝 Status das Funcionalidades

- [x] Home Page (Renderização via Tera).
- [x] Listagem de Clientes (Uso de Mock Services).
- [x] Cadastro de Clientes (Fluxo POST com DTO).
- [x] Layout principal e Parciais (Header/Footer).
- [x] Fluxo de Alteração de dados (Update).
- [x] Fluxo de Exclusão de dados (Delete).

---

## 📄 Licença

Este projeto é para fins educacionais e de livre estudo.

---
Desenvolvido por [Marcos Vinicius](https://github.com/strngrthnall) durante os estudos de Rust.
