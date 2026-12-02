use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
//HashMap contains username and their public keys.
//we need them to be concurrent and also work parallelly in the futuer

pub struct Users {
    pub user_entry: Arc<Mutex<HashMap<String, Vec<u8>>>>,
}
