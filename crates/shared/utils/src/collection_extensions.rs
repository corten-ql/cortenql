// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/collections/CollectionExtensions.kt

/// Grows the list to at least `size` elements. Never shrinks it.
pub fn expand_with<E: Clone>(list: &mut Vec<E>, size: usize, value: E) {
    if list.len() < size {
        list.resize(size, value);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn grows_but_never_shrinks() {
        let mut v = vec![1];
        super::expand_with(&mut v, 3, 0);
        super::expand_with(&mut v, 2, 9);
        assert_eq!(vec![1, 0, 0], v);
    }
}
