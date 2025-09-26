use crate::actions::StoreGet;
use crate::kv_store::KvStore;

/// A macro to generate `StoreGet` trait implementations for `KvStore` for various key types.
///
/// This macro provides three patterns to implement the `StoreGet` trait for a `KvStore` type,
/// each handling key-to-string conversion differently based on the prefix used:
///
/// 1. **No prefix (`$key_type`)**: For types implementing `AsRef<str>` (e.g., `String`, `&str`).
///    The key is converted to a string slice using `AsRef<str>::as_ref`.
/// 2. **Prefix `@` (`@$key_type`)**: For integer types (e.g., `i32`, `u64`) formatted as strings
///    using the `itoa` crate.
/// 3. **Prefix `#` (`#$key_type`)**: For floating-point types (e.g., `f32`, `f64`) formatted as
///    strings using the `ryu` crate.
///
/// # Syntax
///
/// ```ignore
/// impl_store_get!($key_type1, $key_type2, ...); // For AsRef<str> types
/// impl_store_get!(@$key_type1, @$key_type2, ...); // For integer types using itoa
/// impl_store_get!(#$key_type1, #$key_type2, ...); // For floating-point types using ryu
/// ```
///
/// # Examples
///
/// ```
/// use std::collections::HashMap;
///
/// struct KvStore {
///     inner: HashMap<String, String>,
/// }
///
/// impl_store_get!(String, &str); // Implements StoreGet for String and &str
/// impl_store_get!(@i32, @u64);   // Implements StoreGet for i32 and u64 using itoa
/// impl_store_get!(#f32, #f64);   // Implements StoreGet for f32 and f64 using ryu
///
/// let mut store = KvStore {
///     inner: HashMap::new(),
/// };
/// store.inner.insert("42".to_string(), "value".to_string());
///
/// assert_eq!(store.get("42"), Some(&"value".to_string())); // Using &str
/// assert_eq!(store.get(42_i32), Some(&"value".to_string())); // Using i32
/// ```
macro_rules! impl_store_get {
    ($($key_type:ty),+ $(,)?) => {
        $(
            impl StoreGet<$key_type> for KvStore {
                fn get(&self, key: $key_type) -> Option<&String> {
                    self.inner.get(<$key_type as AsRef<str>>::as_ref(&key))
                }
            }
        )+
    };
    ($(@$key_type:ty),+ $(,)?) => {
        $(
            impl StoreGet<$key_type> for KvStore {
                fn get(&self, key: $key_type) -> Option<&String> {
                    let mut buffer = itoa::Buffer::new();
                    let key_str = buffer.format(key);
                    self.inner.get(key_str)
                }
            }
        )+
    };
    ($(#$key_type:ty),+ $(,)?) => {
        $(
            impl StoreGet<$key_type> for KvStore {
                fn get(&self, key: $key_type) -> Option<&String> {
                    let mut buffer = ryu::Buffer::new();
                    let key_str = buffer.format(key);
                    self.inner.get(key_str)
                }
            }
        )+
    };
}

impl_store_get!(String, &str);
impl_store_get!(@u8, @u16, @u32, @u64, @u128, @usize, @i8, @i16, @i32, @i64, @i128, @isize);
impl_store_get!(#f32, #f64);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_empty() {
        let store = KvStore::default();
        let value = store.get("key");

        assert_eq!(value.is_none(), true);
    }

    #[test]
    fn test_get_string() {
        let mut store = KvStore::new();
        store.put("key", "value");
        let value = store.get("key".to_string());

        assert!(value.is_some());
        assert_eq!(value.unwrap(), "value");
    }

    #[test]
    fn test_get_str() {
        let mut store = KvStore::new();
        store.put("key", "value");
        let value = store.get("key");

        assert!(value.is_some());
        assert_eq!(value.unwrap(), "value");
    }

    #[test]
    fn test_get_u8() {
        let mut store = KvStore::new();
        store.put("16", "value");
        let value = store.get(16);

        assert!(value.is_some());
        assert_eq!(value.unwrap(), "value");
    }

    #[test]
    fn test_get_f32() {
        let mut store = KvStore::new();
        store.put("16.1", "value");
        let value = store.get(16.1f32);

        assert!(value.is_some());
        assert_eq!(value.unwrap(), "value");
    }
}
