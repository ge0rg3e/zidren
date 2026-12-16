#[derive(Serialize)]
pub struct Person {
    pub address: Address,
}
#[derive(Serialize)]
pub struct Address {
    pub city: String,
}
