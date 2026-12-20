//! `@scope`: which parts of a schema a client with some scopes can see. The rules are those of upstream's
//! `viaduct.graphql.scopes`.
use std::collections::BTreeSet;

use crate::case::{SchemaSpec, TypeKind, TypeRef, TypeSpec};
use crate::gen::Draw;
use crate::scalars;

/// All scopes that a generated schema can use.
pub const SCOPES: [&str; 3] = ["internal", "partner", "public"];
/// Some of [`SCOPES`].
pub type Scopes = BTreeSet<&'static str>;

/// The `@scope`s of the types of a schema, in its order.
#[derive(Debug, Clone)]
pub struct Scoping(Vec<TypeScopes>);
#[derive(Debug, Clone)]
struct TypeScopes {
    of_type: Scopes,
    /// The scopes of an extension, and the fields, values or members that are in it and not in the type.
    extension: Option<(Scopes, BTreeSet<String>)>,
}

/// Some scopes, but at least one, out of `from`.
pub fn some(from: &Scopes, weight: f64, draw: &mut Draw) -> Scopes {
    let one = *draw.pick(&from.iter().copied().collect::<Vec<_>>());
    from.iter().copied().filter(|scope| *scope == one || draw.chance(weight)).collect()
}

impl Scoping {
    /// Scopes for every type. Most are visible everywhere, or most schemas would break the rules.
    pub fn generate(schema: &SchemaSpec, draw: &mut Draw) -> Self {
        let all = Scopes::from(SCOPES);
        let scopes = schema.types.iter().map(|ty| {
            let of_type = if draw.chance(0.6) { all.clone() } else { some(&all, 0.6, draw) };
            let mut members = members(ty);
            let is_extended = draw.chance(0.5);
            members.retain(|_| draw.chance(0.4));
            let extension = (is_extended && !members.is_empty()).then(|| (some(&of_type, 0.3, draw), members));
            // The type itself must not be empty.
            let extension = extension.filter(|(_, moved)| moved.len() < self::members(ty).len());
            TypeScopes { of_type, extension }
        });
        Self(scopes.collect())
    }

    /// The schema with its scopes.
    pub fn to_sdl(&self, schema: &SchemaSpec) -> String {
        let mut sdl = String::new();
        for (ty, scopes) in schema.types.iter().zip(&self.0) {
            let moved = scopes.extension.as_ref().map(|(_, moved)| moved);
            let is_moved = |name: &str| moved.is_some_and(|moved| moved.contains(name));
            sdl += &print(&only(ty, |name| !is_moved(name)), &scopes.of_type);
            if let Some((scopes, _)) = &scopes.extension {
                let mut extension = only(ty, is_moved);
                match &mut extension.kind {
                    TypeKind::Object { implements, .. } | TypeKind::Interface { implements, .. } => implements.clear(),
                    TypeKind::Input { one_of, .. } => *one_of = false,
                    TypeKind::Union { .. } | TypeKind::Enum { .. } => {}
                }
                sdl += &format!("extend {}", print(&extension, scopes));
            }
        }
        sdl
    }

    /// Whether every type shares a scope with each type that it refers to. Otherwise a schema is refused, since
    /// nobody could ever see the reference. Arguments do not count.
    pub fn follows_rules(&self, schema: &SchemaSpec) -> bool {
        let scopes_of = |name: &str| schema.types.iter().zip(&self.0).find(|(ty, _)| ty.name == name).map(|(_, s)| s);
        schema.types.iter().zip(&self.0).all(|(ty, scopes)| {
            let mut references = references(ty).into_iter().filter_map(|(_, name)| scopes_of(&name));
            references.all(|other| !scopes.of_type.is_disjoint(&other.of_type))
        })
    }

    /// What somebody with these scopes sees. A member is there if the definition that has it is in one of the
    /// scopes and its type is there, and a type is there if it has anything. So types that only lead to each other
    /// are not in the result, although upstream keeps some of them.
    pub fn view(&self, schema: &SchemaSpec, selected: &Scopes) -> SchemaSpec {
        let types = schema.types.iter().zip(&self.0);
        let visible: Vec<_> = types.map(|(ty, scopes)| visible(ty, scopes, selected)).collect();
        let mut alive = BTreeSet::new();
        loop {
            let is_alive = |name: &str| scalars::is_scalar(name) || alive.contains(name);
            let has_any = |ty: &&TypeSpec| references(ty).iter().any(|(_, name)| is_alive(name));
            let more: BTreeSet<_> = visible.iter().filter(has_any).map(|ty| ty.name.clone()).collect();
            if more == alive {
                break;
            }
            alive = more;
        }
        let is_alive = |name: &str| scalars::is_scalar(name) || alive.contains(name);
        let types = visible.iter().filter(|ty| is_alive(&ty.name)).map(|ty| {
            let dead = references(ty).into_iter().filter(|(_, name)| !is_alive(name)).map(|(member, _)| member);
            let dead: BTreeSet<_> = dead.collect();
            let mut ty = only(ty, |name| !dead.contains(name));
            if let TypeKind::Object { implements, .. } | TypeKind::Interface { implements, .. } = &mut ty.kind {
                implements.retain(|name| is_alive(name));
            }
            ty
        });
        SchemaSpec { types: types.collect() }
    }

    /// Whether a type that has something for these scopes is not in the view, and refers to itself through others.
    /// Upstream removes types in one pass, so whether it notices in time depends on the names.
    pub fn loses_circle(&self, schema: &SchemaSpec, selected: &Scopes) -> bool {
        let view = self.view(schema, selected);
        let lost =
            schema.types.iter().zip(&self.0).filter(|(ty, scopes)| {
                view.get(&ty.name).is_none() && !members(&visible(ty, scopes, selected)).is_empty()
            });
        lost.into_iter().any(|(ty, _)| {
            let (mut reached, mut pending) = (BTreeSet::new(), vec![ty.name.clone()]);
            while let Some(ty) = pending.pop().and_then(|name| schema.types.iter().find(|ty| ty.name == name)) {
                let names = references(ty).into_iter().map(|(_, name)| name).filter(|name| !scalars::is_scalar(name));
                pending.extend(names.filter(|name| reached.insert(name.clone())));
            }
            reached.contains(&ty.name)
        })
    }
}

fn visible(ty: &TypeSpec, scopes: &TypeScopes, selected: &Scopes) -> TypeSpec {
    let sees_type = !scopes.of_type.is_disjoint(selected);
    let is_visible = |name: &str| match &scopes.extension {
        Some((extension, moved)) if moved.contains(name) => !extension.is_disjoint(selected),
        _ => sees_type,
    };
    let mut ty = only(ty, is_visible);
    if let (false, TypeKind::Object { implements, .. } | TypeKind::Interface { implements, .. }) =
        (sees_type, &mut ty.kind)
    {
        implements.clear();
    }
    ty
}
fn print(ty: &TypeSpec, scopes: &Scopes) -> String {
    let sdl = SchemaSpec { types: vec![ty.clone()] }.to_sdl();
    let names: Vec<_> = scopes.iter().map(|scope| format!("{scope:?}")).collect();
    let names = if scopes.len() == SCOPES.len() { "\"*\"".to_owned() } else { names.join(", ") };
    let end = if matches!(ty.kind, TypeKind::Union { .. }) { " =" } else { " {" };
    sdl.replacen(end, &format!(" @scope(to: [{names}]){end}"), 1)
}
/// The names of the fields, values or members.
fn members(ty: &TypeSpec) -> BTreeSet<String> {
    match &ty.kind {
        TypeKind::Object { fields, .. } | TypeKind::Interface { fields, .. } => {
            fields.iter().map(|field| field.name.clone()).collect()
        }
        TypeKind::Input { fields, .. } => fields.iter().map(|field| field.name.clone()).collect(),
        TypeKind::Union { members } => members.iter().cloned().collect(),
        TypeKind::Enum { values } => values.iter().cloned().collect(),
    }
}
/// The type with some of its members.
fn only(ty: &TypeSpec, keep: impl Fn(&str) -> bool) -> TypeSpec {
    let mut ty = ty.clone();
    match &mut ty.kind {
        TypeKind::Object { fields, .. } | TypeKind::Interface { fields, .. } => fields.retain(|f| keep(&f.name)),
        TypeKind::Input { fields, .. } => fields.retain(|field| keep(&field.name)),
        TypeKind::Union { members } => members.retain(|name| keep(name)),
        TypeKind::Enum { values } => values.retain(|name| keep(name)),
    }
    ty
}
/// The members and interfaces, each with the type that it refers to. A value of an enum counts as a scalar.
fn references(ty: &TypeSpec) -> Vec<(String, String)> {
    let to = |name: &String, ty: &TypeRef| (name.clone(), ty.name().to_owned());
    let same = |name: &String| (name.clone(), name.clone());
    match &ty.kind {
        TypeKind::Object { fields, implements } | TypeKind::Interface { fields, implements } => {
            fields.iter().map(|field| to(&field.name, &field.ty)).chain(implements.iter().map(same)).collect()
        }
        TypeKind::Input { fields, .. } => fields.iter().map(|field| to(&field.name, &field.ty)).collect(),
        TypeKind::Union { members } => members.iter().map(same).collect(),
        TypeKind::Enum { values } => values.iter().map(|value| (value.clone(), "String".to_owned())).collect(),
    }
}
