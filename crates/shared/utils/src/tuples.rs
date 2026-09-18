// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/memoize/Tuples.kt
use std::fmt;

macro_rules! tuple {
    ($format:literal, $name:ident { $($field:ident: $t:ident),* }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
        pub struct $name<$($t),*> { $(pub $field: $t),* }
        impl<$($t),*> $name<$($t),*> {
            #[allow(clippy::too_many_arguments)]
            pub fn new($($field: $t),*) -> Self {
                Self { $($field),* }
            }
        }
        impl<$($t: fmt::Display),*> fmt::Display for $name<$($t),*> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, $format, $(self.$field),*)
            }
        }
    };
}
tuple!("({}, {}, {}, {})", Quadruple { first: A, second: B, third: C, fourth: D });
tuple!("({}, {}, {}, {}, {})", Quintuple { first: A, second: B, third: C, fourth: D, fifth: E });
tuple!("({}, {}, {}, {}, {}, {})", Sextuple {
    first: A, second: B, third: C, fourth: D, fifth: E, sixth: F
});
tuple!("({}, {}, {}, {}, {}, {}, {})", Septuple {
    first: A, second: B, third: C, fourth: D, fifth: E, sixth: F, seventh: G
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_like_kotlin_tuples() {
        assert_eq!("(1, a, 2, b)", Quadruple::new(1, "a", 2, "b").to_string());
        assert_eq!("(1, 2, 3, 4, 5)", Quintuple::new(1, 2, 3, 4, 5).to_string());
        assert_eq!("(1, 2, 3, 4, 5, 6)", Sextuple::new(1, 2, 3, 4, 5, 6).to_string());
        assert_eq!("(1, 2, 3, 4, 5, 6, 7)", Septuple::new(1, 2, 3, 4, 5, 6, 7).to_string());
    }
}
