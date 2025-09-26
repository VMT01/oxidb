use std::borrow::Cow;
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct KvStore {
    pub(crate) inner: HashMap<String, String>,
}

impl KvStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn put<K, V>(&mut self, key: K, value: V)
    where
        K: Into<Cow<'static, str>>,
        V: Into<Cow<'static, str>>,
    {
        self.inner
            .insert(key.into().into_owned(), value.into().into_owned());
    }

    // pub fn get<K>(&self, key: K) -> Option<&String>
    // where
    //     K: AsRef<str>,
    // {
    //     self.inner.get(key.as_ref())
    // }

    pub fn delete<K>(&mut self, key: K) -> bool
    where
        K: AsRef<str>,
    {
        self.inner.remove(key.as_ref()).is_some()
    }

    pub fn length(&self) -> usize {
        self.inner.len()
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }
}
