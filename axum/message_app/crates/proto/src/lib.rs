use serde::{Deserialize, Serialize};

//choosing  internally tagged cos, we have one type and then,
//alternatively some field inside it for eg type lookup, userbnamne: bob
//feels like it'll be easier to parse

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub enum ClientMsg {
    Lookup { username: String },
    Register { username: String, pub_key: [u8; 32] },
}

//internal type doesnt allow tuple variants
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub enum ServerMsg {
    NameTaken,
    UserNotFound { username: String }, //this is to let the client know which lookup
    //actually failed since the client cant know which reqponse is for which
    //request.
    LookupSuccess { username: String, pub_key: [u8; 32] },
    RegistrationSuccessful,
}
