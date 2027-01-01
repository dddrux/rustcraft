use std::collections::HashMap;

/// Registro genérico nome -> id numérico denso. Base de blocos, itens, mobs e mods.
/// IDs são índices de Vec: lookup O(1) no hot path, nome só na carga.
#[derive(Clone)]
pub struct Registry<T> { items: Vec<T>, names: HashMap<String, u16> }

impl<T> Default for Registry<T> { fn default() -> Self { Self { items: vec![], names: HashMap::new() } } }

impl<T> Registry<T> {
    pub fn register(&mut self, name: &str, v: T) -> u16 {
        assert!(!self.names.contains_key(name), "duplicado: {name}");
        let id = self.items.len() as u16;
        self.items.push(v);
        self.names.insert(name.into(), id);
        id
    }
    pub fn get(&self, id: u16) -> &T { &self.items[id as usize] }
    pub fn id(&self, name: &str) -> Option<u16> { self.names.get(name).copied() }
    pub fn names(&self) -> impl Iterator<Item = &str> { self.names.keys().map(String::as_str) }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
}

#[cfg(test)]
mod t {
    use super::*;
    #[test] fn reg() {
        let mut r = Registry::default();
        let a = r.register("air", 0); let b = r.register("stone", 1);
        assert_eq!((a, b, r.id("stone")), (0, 1, Some(1)));
    }
}
