// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/memoize/IdentityKeys.kt
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// Kotlin: `System.identityHashCode` and `===`. The address is only unique while the value
/// is alive, so the keys below own their components.
pub trait Identity {
    fn identity(&self) -> usize;
}
impl<T: ?Sized> Identity for Arc<T> {
    fn identity(&self) -> usize {
        Arc::as_ptr(self).cast::<()>() as usize
    }
}
impl<T: Identity> Identity for Option<T> {
    fn identity(&self) -> usize {
        self.as_ref().map_or(0, Identity::identity)
    }
}

macro_rules! identity_tuple {
    ($name:ident { $($field:ident: $t:ident),* }) => {
        /// A tuple key that compares its components by reference identity.
        #[derive(Debug, Clone)]
        pub struct $name<$($t),*> { $(pub $field: $t),* }
        impl<$($t),*> $name<$($t),*> {
            #[allow(clippy::too_many_arguments)]
            pub fn new($($field: $t),*) -> Self {
                Self { $($field),* }
            }
        }
        impl<$($t: Identity),*> PartialEq for $name<$($t),*> {
            fn eq(&self, other: &Self) -> bool {
                $(self.$field.identity() == other.$field.identity())&&*
            }
        }
        impl<$($t: Identity),*> Eq for $name<$($t),*> {}
        impl<$($t: Identity),*> Hash for $name<$($t),*> {
            fn hash<HH: Hasher>(&self, state: &mut HH) {
                $(self.$field.identity().hash(state);)*
            }
        }
    };
}
identity_tuple!(IdentityPair { first: A, second: B });
identity_tuple!(IdentityTriple { first: A, second: B, third: C });
identity_tuple!(IdentityQuadruple { first: A, second: B, third: C, fourth: D });
identity_tuple!(IdentityQuintuple { first: A, second: B, third: C, fourth: D, fifth: E });
identity_tuple!(IdentitySextuple { first: A, second: B, third: C, fourth: D, fifth: E, sixth: F });
identity_tuple!(IdentitySeptuple {
    first: A, second: B, third: C, fourth: D, fifth: E, sixth: F, seventh: G
});
