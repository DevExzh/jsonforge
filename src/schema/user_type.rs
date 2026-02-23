use syn::{GenericArgument, Lifetime, PathArguments, Type, TypePath, TypeReference, TypeSlice};

use crate::error::{ForgeError, ForgeResult};

/// The semantic class of a user-supplied struct field type.
///
/// Covers only the types that `json_forge` can map to JSON values and
/// round-trip back to Rust literals.  Anything not listed maps to
/// [`FieldType::Opaque`], which blocks code generation.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldType {
    /// `&'static str`
    StaticStr,
    /// `String`
    OwnedString,
    /// `bool`
    Bool,
    /// Any integer primitive: `i8 … i64`, `u8 … u64`, `isize`, `usize`.
    Int,
    /// `f32` or `f64`.
    Float,
    /// `&'static [T]`
    StaticSlice(Box<FieldType>),
    /// `Vec<T>`
    OwnedVec(Box<FieldType>),
    /// `Option<T>`
    Optional(Box<FieldType>),
    /// Any type the macro cannot introspect (no code generation possible).
    Opaque,
    /// An opaque type trusted to implement `serde::Deserialize`.
    /// Only produced when the `serde` Cargo feature is enabled.
    /// Accepted for any JSON value; **not** embeddable as a static literal.
    #[cfg(feature = "serde")]
    Serde,
}

/// Classify a `syn::Type` into a [`FieldType`].
pub fn classify(ty: &Type) -> FieldType {
    match ty {
        Type::Reference(TypeReference {
            lifetime,
            mutability: None,
            elem,
            ..
        }) => classify_reference(lifetime.as_ref(), elem),
        Type::Path(tp) => classify_path(tp),
        _ => FieldType::Opaque,
    }
}

fn classify_reference(lifetime: Option<&Lifetime>, elem: &Type) -> FieldType {
    let is_static = lifetime.map(|lt| lt.ident == "static").unwrap_or(false);
    if !is_static {
        return FieldType::Opaque;
    }
    match elem {
        Type::Path(tp) if tp.path.is_ident("str") => FieldType::StaticStr,
        Type::Slice(TypeSlice { elem, .. }) => FieldType::StaticSlice(Box::new(classify(elem))),
        _ => FieldType::Opaque,
    }
}

fn classify_path(tp: &TypePath) -> FieldType {
    let seg = match tp.path.segments.last() {
        Some(s) => s,
        None => return FieldType::Opaque,
    };

    match seg.ident.to_string().as_str() {
        "String" => FieldType::OwnedString,
        "bool" => FieldType::Bool,
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128"
        | "usize" => FieldType::Int,
        "f32" | "f64" => FieldType::Float,
        "Vec" => first_generic_type(&seg.arguments)
            .map(|t| FieldType::OwnedVec(Box::new(classify(t))))
            .unwrap_or(FieldType::Opaque),
        "Option" => first_generic_type(&seg.arguments)
            .map(|t| FieldType::Optional(Box::new(classify(t))))
            .unwrap_or(FieldType::Opaque),
        _ => {
            #[cfg(feature = "serde")]
            return FieldType::Serde;
            #[cfg(not(feature = "serde"))]
            return FieldType::Opaque;
        },
    }
}

fn first_generic_type(args: &PathArguments) -> Option<&Type> {
    match args {
        PathArguments::AngleBracketed(ab) => ab.args.iter().find_map(|a| {
            if let GenericArgument::Type(t) = a {
                Some(t)
            } else {
                None
            }
        }),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// JSON validation
// ---------------------------------------------------------------------------

/// Validate a JSON value against a [`FieldType`].
///
/// Returns a human-readable error if the value is incompatible.
pub fn validate(val: &serde_json::Value, ft: &FieldType, ctx: &str) -> ForgeResult<()> {
    use serde_json::Value;

    match (val, ft) {
        (Value::Null, FieldType::Optional(_)) => Ok(()),
        // When the `serde` feature is enabled, trust any JSON value for opaque serde types.
        #[cfg(feature = "serde")]
        (_, FieldType::Serde) => Ok(()),
        (Value::Null, _) => Err(ForgeError::call_site(format!(
            "{ctx}: JSON null requires `Option<T>`"
        ))),
        (_, FieldType::Optional(inner)) => validate(val, inner, ctx),
        (Value::String(_), FieldType::StaticStr | FieldType::OwnedString) => Ok(()),
        (Value::Bool(_), FieldType::Bool) => Ok(()),
        (Value::Number(n), FieldType::Int) if n.is_i64() || n.is_u64() => Ok(()),
        (Value::Number(_), FieldType::Float) => Ok(()),
        (Value::Array(arr), FieldType::StaticSlice(inner) | FieldType::OwnedVec(inner)) => {
            for (i, item) in arr.iter().enumerate() {
                validate(item, inner, &format!("{ctx}[{i}]"))?;
            }
            Ok(())
        },
        (Value::Number(n), FieldType::Int) => Err(ForgeError::call_site(format!(
            "{ctx}: number `{n}` is not an integer; use `f32` or `f64`"
        ))),
        _ => Err(ForgeError::call_site(format!(
            "{ctx}: JSON value `{val}` is incompatible with the declared field type"
        ))),
    }
}
