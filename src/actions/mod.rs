mod get;

/// A trait for retrieving values from a key-value store using a generic key type.
///
/// The `StoreGet` trait provides a method to fetch a value associated with a given key
/// from a key-value store. It is generic over the key type `K`, allowing flexibility in
/// the types of keys used to query the store.
///
/// # Examples
///
/// ```
/// use std::collections::HashMap;
///
/// use oxidb::actions::StoreGet;
///
/// struct KvStore {
///     inner: HashMap<String, String>,
/// }
///
/// impl<K> StoreGet<K> for KvStore
/// {
///     fn get(&self, key: K) -> Option<&String> {
///         self.inner.get(key) // Depend on which kind of type
///     }
/// }
///
/// let mut store = KvStore {
///     inner: HashMap::new(),
/// };
/// store.inner.insert("key".to_string(), "value".to_string());
/// assert_eq!(store.get("key"), Some(&"value".to_string()));
/// assert_eq!(store.get("missing"), None);
/// ```
pub trait StoreGet<K> {
    /// Retrieves a reference to the value associated with the given key.
    ///
    /// Returns `Some(&String)` if the key exists in the store, or `None` if it does not.
    ///
    /// # Parameters
    ///
    /// * `key` - The key of type `K` used to look up the value.
    ///
    /// # Returns
    ///
    /// An `Option` containing a reference to the stored `String` value, or `None` if the key is not found.
    fn get(&self, key: K) -> Option<&String>;
}
