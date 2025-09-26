use oxidb::prelude::{KvStore, StoreGet};

fn main() {
    let mut store = KvStore::new();
    store.put("key", "value");

    let value = store.get("key".to_string());
    dbg!(value);
}
