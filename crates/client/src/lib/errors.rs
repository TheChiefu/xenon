#[derive(Clone, Debug)]
pub enum Error {
    NotSignedIn,
    InvalidServerUrl(String),
    UnsupportedScheme(String),
    Request(String),
    Server(String),
    Storage(String),
}
