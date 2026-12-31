//! Asset format schema snapshot guard (#7071): traces every serialized data type in
//! `opensacred-data` through a custom `serde::Deserializer` and pins both the container/enum
//! layouts and binary format version constants against
//! `crates/opensacred-data/asset-layouts/<ASSET_FORMAT_VERSION>.ron`.
//!
//! Any structural change to an on-disk asset format (adding, removing, renaming, or retyping a
//! field or enum variant, or bumping a binary container version) fails this test until
//! [`converted::ASSET_FORMAT_VERSION`] is bumped and the snapshot is regenerated with
//! `UPDATE_ASSET_LAYOUT=1 cargo nextest run -p opensacred-data -E 'test(/layouts::/)'`.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::fs;
use std::path::PathBuf;

use serde::Serialize;
use serde::de::value::U32Deserializer;
use serde::de::{
    self, DeserializeOwned, DeserializeSeed, Deserializer, EnumAccess, MapAccess, SeqAccess,
    VariantAccess, Visitor,
};
use serde::ser::{
    self, SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple,
    SerializeTupleStruct, SerializeTupleVariant, Serializer,
};

use crate::{converted, heroes, luau, netscript, sound, tables, world};

/// A traced serde type format.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
enum Format {
    Unknown,
    Unit,
    Bool,
    I8,
    I16,
    I32,
    I64,
    I128,
    U8,
    U16,
    U32,
    U64,
    U128,
    F32,
    F64,
    Char,
    Str,
    Bytes,
    Option(Box<Format>),
    Seq(Box<Format>),
    Map {
        key: Box<Format>,
        value: Box<Format>,
    },
    Tuple(Vec<Format>),
    TypeName(String),
}

impl Format {
    fn unify(&mut self, other: Format) -> Result<(), String> {
        match (self, other) {
            (lhs, Format::Unknown) => {
                let _ = lhs;
                Ok(())
            }
            (lhs @ Format::Unknown, rhs) => {
                *lhs = rhs;
                Ok(())
            }
            (Format::Option(a), Format::Option(b)) | (Format::Seq(a), Format::Seq(b)) => {
                a.unify(*b)
            }
            (Format::Map { key: ak, value: av }, Format::Map { key: bk, value: bv }) => {
                ak.unify(*bk)?;
                av.unify(*bv)
            }
            (Format::Tuple(a), Format::Tuple(b)) if a.len() == b.len() => {
                for (x, y) in a.iter_mut().zip(b) {
                    x.unify(y)?;
                }
                Ok(())
            }
            (lhs, rhs) if *lhs == rhs => Ok(()),
            (lhs, rhs) => Err(format!("format mismatch: {lhs:?} vs {rhs:?}")),
        }
    }

    fn check_complete(&self, container: &str) -> Result<(), String> {
        match self {
            Format::Unknown => Err(format!("{container}: unresolved Unknown format")),
            Format::Option(inner) | Format::Seq(inner) => inner.check_complete(container),
            Format::Map { key, value } => {
                key.check_complete(container)?;
                value.check_complete(container)
            }
            Format::Tuple(items) => {
                for item in items {
                    item.check_complete(container)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// A named field or variant entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Named<T> {
    name: String,
    value: T,
}

/// A traced enum variant shape.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
enum VariantFormat {
    Unknown,
    Unit,
    NewType(Box<Format>),
    Tuple(Vec<Format>),
    Struct(Vec<Named<Format>>),
}

impl VariantFormat {
    fn unify(&mut self, other: VariantFormat) -> Result<(), String> {
        match (self, other) {
            (_, VariantFormat::Unknown) => Ok(()),
            (lhs @ VariantFormat::Unknown, rhs) => {
                *lhs = rhs;
                Ok(())
            }
            (VariantFormat::Unit, VariantFormat::Unit) => Ok(()),
            (VariantFormat::NewType(a), VariantFormat::NewType(b)) => a.unify(*b),
            (VariantFormat::Tuple(a), VariantFormat::Tuple(b)) if a.len() == b.len() => {
                for (x, y) in a.iter_mut().zip(b) {
                    x.unify(y)?;
                }
                Ok(())
            }
            (VariantFormat::Struct(a), VariantFormat::Struct(b)) if a.len() == b.len() => {
                for (x, y) in a.iter_mut().zip(b) {
                    if x.name != y.name {
                        return Err(format!("field mismatch: {} vs {}", x.name, y.name));
                    }
                    x.value.unify(y.value)?;
                }
                Ok(())
            }
            (lhs, rhs) => Err(format!("variant mismatch: {lhs:?} vs {rhs:?}")),
        }
    }

    fn check_complete(&self, container: &str) -> Result<(), String> {
        match self {
            VariantFormat::Unknown => Err(format!("{container}: unresolved enum variant")),
            VariantFormat::Unit => Ok(()),
            VariantFormat::NewType(inner) => inner.check_complete(container),
            VariantFormat::Tuple(items) => {
                for item in items {
                    item.check_complete(container)?;
                }
                Ok(())
            }
            VariantFormat::Struct(fields) => {
                for field in fields {
                    field.value.check_complete(container)?;
                }
                Ok(())
            }
        }
    }
}

/// A traced struct or enum container.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
enum Container {
    UnitStruct,
    NewTypeStruct(Box<Format>),
    TupleStruct(Vec<Format>),
    Struct(Vec<Named<Format>>),
    Enum(BTreeMap<u32, Named<VariantFormat>>),
}

impl Container {
    fn unify(&mut self, other: Container) -> Result<(), String> {
        match (self, other) {
            (Container::UnitStruct, Container::UnitStruct) => Ok(()),
            (Container::NewTypeStruct(a), Container::NewTypeStruct(b)) => a.unify(*b),
            (Container::TupleStruct(a), Container::TupleStruct(b)) if a.len() == b.len() => {
                for (x, y) in a.iter_mut().zip(b) {
                    x.unify(y)?;
                }
                Ok(())
            }
            (Container::Struct(a), Container::Struct(b)) if a.len() == b.len() => {
                for (x, y) in a.iter_mut().zip(b) {
                    if x.name != y.name {
                        return Err(format!("field mismatch: {} vs {}", x.name, y.name));
                    }
                    x.value.unify(y.value)?;
                }
                Ok(())
            }
            (Container::Enum(a), Container::Enum(b)) => {
                for (idx, var) in b {
                    match a.entry(idx) {
                        Entry::Vacant(slot) => {
                            slot.insert(var);
                        }
                        Entry::Occupied(mut slot) => {
                            if slot.get().name != var.name {
                                return Err(format!(
                                    "variant {idx} mismatch: {} vs {}",
                                    slot.get().name,
                                    var.name
                                ));
                            }
                            slot.get_mut().value.unify(var.value)?;
                        }
                    }
                }
                Ok(())
            }
            (lhs, rhs) => Err(format!("container mismatch: {lhs:?} vs {rhs:?}")),
        }
    }

    fn check_complete(&self, name: &str) -> Result<(), String> {
        match self {
            Container::UnitStruct => Ok(()),
            Container::NewTypeStruct(inner) => inner.check_complete(name),
            Container::TupleStruct(items) => {
                for item in items {
                    item.check_complete(name)?;
                }
                Ok(())
            }
            Container::Struct(fields) => {
                for field in fields {
                    field
                        .value
                        .check_complete(&format!("{name}.{}", field.name))?;
                }
                Ok(())
            }
            Container::Enum(variants) => {
                for variant in variants.values() {
                    variant.value.check_complete(name)?;
                }
                Ok(())
            }
        }
    }
}

type Registry = BTreeMap<String, Container>;

#[derive(Debug)]
struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl de::Error for Error {
    fn custom<T: fmt::Display>(message: T) -> Self {
        Self(message.to_string())
    }
}

struct Variants {
    count: usize,
    next: usize,
    traced: BTreeSet<usize>,
}

#[derive(Default)]
struct Trace {
    layout: Registry,
    variants: BTreeMap<String, Variants>,
    within: Vec<String>,
    scope: &'static str,
    /// Structs whose `FIELDS` slice includes `#[serde(alias = "...")]` entries, keyed by scoped
    /// name: `(raw_fields, seq_formats)` resolved against canonical names collected via `Serialize`.
    aliased: BTreeMap<String, (&'static [&'static str], Vec<Format>)>,
    /// Canonical struct field names observed via `Serialize`, keyed by scoped name.
    canonical_fields: BTreeMap<String, Vec<&'static str>>,
}

impl Trace {
    fn scoped(&self, name: &'static str) -> String {
        format!("{}::{name}", self.scope)
    }

    fn recursing(&self) -> bool {
        let mut seen = BTreeSet::new();
        self.within.iter().any(|name| !seen.insert(name.as_str()))
    }

    fn variant(&mut self, key: String, count: usize) -> usize {
        let recursing = self.within.contains(&key);
        let variants = self.variants.entry(key).or_insert_with(|| Variants {
            count,
            next: 0,
            traced: BTreeSet::new(),
        });
        let variant = if recursing {
            0
        } else {
            variants.next += 1;
            (variants.next - 1) % count
        };
        variants.traced.insert(variant);
        variant
    }

    fn in_part(&self) -> Vec<String> {
        self.variants
            .iter()
            .filter(|(_, variants)| variants.traced.len() < variants.count)
            .map(|(name, _)| name.clone())
            .collect()
    }

    fn record(&mut self, key: String, container: Container) -> Result<(), Error> {
        match self.layout.entry(key.clone()) {
            Entry::Vacant(slot) => {
                slot.insert(container);
                Ok(())
            }
            Entry::Occupied(mut slot) => slot
                .get_mut()
                .unify(container)
                .map_err(|e| Error(format!("container {key}: {e}"))),
        }
    }
}

const ROUNDS: usize = 10_000;

fn root<T: Serialize + DeserializeOwned>(
    scope: &'static str,
    trace: &mut Trace,
) -> Result<(), Error> {
    trace.scope = scope;
    let mut format = Format::Unknown;
    let value = T::deserialize(Tracer {
        trace,
        format: &mut format,
    })?;
    value
        .serialize(FieldCollector {
            scope,
            fields: &mut trace.canonical_fields,
        })
        .map_err(|e| Error(format!("collecting canonical struct fields: {e}")))?;
    Ok(())
}

fn layout_of(roots: impl Fn(&mut Trace) -> Result<(), Error>) -> Registry {
    let mut trace = Trace::default();
    for _ in 0..ROUNDS {
        roots(&mut trace).unwrap_or_else(|e| panic!("tracing asset layout: {e}"));
        if trace.in_part().is_empty() {
            break;
        }
    }
    let in_part = trace.in_part();
    assert!(in_part.is_empty(), "enums traced in part: {in_part:?}");
    let aliased = std::mem::take(&mut trace.aliased);
    for (key, (raw_fields, formats)) in aliased {
        let canonical = trace.canonical_fields.get(&key).unwrap_or_else(|| {
            panic!("aliased struct {key} was never serialized to resolve canonical field names")
        });
        assert_eq!(
            canonical.len(),
            formats.len(),
            "aliased struct {key}: canonical field count {} != traced field count {} \
             (raw fields: {raw_fields:?})",
            canonical.len(),
            formats.len()
        );
        trace
            .record(key, Container::Struct(named(canonical, formats)))
            .unwrap_or_else(|e| panic!("recording aliased struct: {e}"));
    }
    for (name, container) in &trace.layout {
        container
            .check_complete(name)
            .unwrap_or_else(|e| panic!("incomplete layout for {name}: {e}"));
    }
    trace.layout
}

struct Tracer<'a> {
    trace: &'a mut Trace,
    format: &'a mut Format,
}

impl Tracer<'_> {
    fn elements<'de, V: Visitor<'de>>(
        &mut self,
        count: usize,
        visitor: V,
    ) -> Result<(V::Value, Vec<Format>), Error> {
        let mut formats: Vec<Format> = (0..count).map(|_| Format::Unknown).collect();
        let value = visitor.visit_seq(Elements {
            trace: &mut *self.trace,
            formats: formats.iter_mut(),
        })?;
        Ok((value, formats))
    }

    /// Dynamically traces as many sequence elements as `visitor` pulls (up to `limit`), so
    /// structs whose `FIELDS` slice carries `#[serde(alias = "...")]` entries record only their
    /// real fields in declaration order.
    fn dynamic_elements<'de, V: Visitor<'de>>(
        &mut self,
        limit: usize,
        visitor: V,
    ) -> Result<(V::Value, Vec<Format>), Error> {
        let mut formats = Vec::with_capacity(limit);
        let value = visitor.visit_seq(DynamicElements {
            trace: &mut *self.trace,
            remaining: limit,
            formats: &mut formats,
        })?;
        Ok((value, formats))
    }

    fn container<T>(
        self,
        name: &'static str,
        inner: impl FnOnce(&mut Self) -> Result<(T, Container), Error>,
    ) -> Result<T, Error> {
        let key = self.trace.scoped(name);
        let mut this = self;
        this.trace.within.push(key.clone());
        let traced = inner(&mut this);
        this.trace.within.pop();
        let (value, container) = traced?;
        this.trace.record(key.clone(), container)?;
        *this.format = Format::TypeName(key);
        Ok(value)
    }
}

fn named(fields: &[&str], formats: Vec<Format>) -> Vec<Named<Format>> {
    fields
        .iter()
        .zip(formats)
        .map(|(name, value)| Named {
            name: (*name).to_owned(),
            value,
        })
        .collect()
}

macro_rules! scalars {
    ($($method:ident: $format:ident, $visit:ident($value:expr);)*) => {
        $(
            fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
                *self.format = Format::$format;
                visitor.$visit($value)
            }
        )*
    };
}

impl<'de> Deserializer<'de> for Tracer<'_> {
    type Error = Error;

    scalars! {
        deserialize_bool: Bool, visit_bool(true);
        deserialize_i8: I8, visit_i8(1);
        deserialize_i16: I16, visit_i16(1);
        deserialize_i32: I32, visit_i32(1);
        deserialize_i64: I64, visit_i64(1);
        deserialize_i128: I128, visit_i128(1);
        deserialize_u8: U8, visit_u8(1);
        deserialize_u16: U16, visit_u16(1);
        deserialize_u32: U32, visit_u32(1);
        deserialize_u64: U64, visit_u64(1);
        deserialize_u128: U128, visit_u128(1);
        deserialize_f32: F32, visit_f32(1.0);
        deserialize_f64: F64, visit_f64(1.0);
        deserialize_char: Char, visit_char('a');
        deserialize_str: Str, visit_str("a");
        deserialize_string: Str, visit_str("a");
        deserialize_bytes: Bytes, visit_bytes(&[1]);
        deserialize_byte_buf: Bytes, visit_bytes(&[1]);
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        *self.format = Format::Unit;
        visitor.visit_unit()
    }

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error("deserialize_any cannot be traced".to_owned()))
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let mut inner = Format::Unknown;
        let value = if self.trace.recursing() {
            visitor.visit_none()
        } else {
            visitor.visit_some(Tracer {
                trace: &mut *self.trace,
                format: &mut inner,
            })
        }?;
        *self.format = Format::Option(Box::new(inner));
        Ok(value)
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.container(name, |_| Ok((visitor.visit_unit()?, Container::UnitStruct)))
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.container(name, |this| {
            let mut inner = Format::Unknown;
            let value = visitor.visit_newtype_struct(Tracer {
                trace: &mut *this.trace,
                format: &mut inner,
            })?;
            Ok((value, Container::NewTypeStruct(Box::new(inner))))
        })
    }

    fn deserialize_seq<V: Visitor<'de>>(mut self, visitor: V) -> Result<V::Value, Error> {
        let count = usize::from(!self.trace.recursing());
        let (value, mut formats) = self.elements(count, visitor)?;
        let element = formats.pop().unwrap_or(Format::Unknown);
        *self.format = Format::Seq(Box::new(element));
        Ok(value)
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        mut self,
        count: usize,
        visitor: V,
    ) -> Result<V::Value, Error> {
        let (value, formats) = self.elements(count, visitor)?;
        *self.format = Format::Tuple(formats);
        Ok(value)
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        count: usize,
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.container(name, |this| {
            let (value, formats) = this.elements(count, visitor)?;
            Ok((value, Container::TupleStruct(formats)))
        })
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let (mut key, mut value) = (Format::Unknown, Format::Unknown);
        let entries = Entries {
            entry: (!self.trace.recursing()).then_some((&mut key, &mut value)),
            trace: &mut *self.trace,
            value: None,
        };
        let map = visitor.visit_map(entries)?;
        *self.format = Format::Map {
            key: Box::new(key),
            value: Box::new(value),
        };
        Ok(map)
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        let key = self.trace.scoped(name);
        let mut this = self;
        this.trace.within.push(key.clone());
        let traced = this.dynamic_elements(fields.len(), visitor);
        this.trace.within.pop();
        let (value, formats) = traced?;
        if formats.len() == fields.len() {
            this.trace
                .record(key.clone(), Container::Struct(named(fields, formats)))?;
        } else {
            this.trace
                .aliased
                .entry(key.clone())
                .and_modify(|(_, prev)| {
                    for (lhs, rhs) in prev.iter_mut().zip(&formats) {
                        let _ = lhs.unify(rhs.clone());
                    }
                })
                .or_insert((fields, formats));
        }
        *this.format = Format::TypeName(key);
        Ok(value)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        let key = self.trace.scoped(name);
        let index = self.trace.variant(key, variants.len());
        self.container(name, |this| {
            let mut format = VariantFormat::Unknown;
            let value = visitor.visit_enum(Variant {
                trace: &mut *this.trace,
                index,
                format: &mut format,
            })?;
            let index32 = u32::try_from(index).map_err(de::Error::custom)?;
            let variant = Named {
                name: variants[index].to_owned(),
                value: format,
            };
            Ok((value, Container::Enum(BTreeMap::from([(index32, variant)]))))
        })
    }

    fn deserialize_identifier<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error(
            "bare identifier outside enum cannot be traced".to_owned(),
        ))
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_unit()
    }

    fn is_human_readable(&self) -> bool {
        true
    }
}

struct DynamicElements<'a> {
    trace: &'a mut Trace,
    remaining: usize,
    formats: &'a mut Vec<Format>,
}

impl<'de> SeqAccess<'de> for DynamicElements<'_> {
    type Error = Error;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Error> {
        if self.remaining == 0 {
            return Ok(None);
        }
        self.remaining -= 1;
        let mut format = Format::Unknown;
        let value = seed.deserialize(Tracer {
            trace: &mut *self.trace,
            format: &mut format,
        })?;
        self.formats.push(format);
        Ok(Some(value))
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.remaining)
    }
}

/// Minimal `Serializer` that walks a constructed value to record canonical (non-alias) struct
/// field names for structs whose `Deserialize` `FIELDS` slice includes `#[serde(alias = "...")]`.
struct FieldCollector<'a> {
    scope: &'static str,
    fields: &'a mut BTreeMap<String, Vec<&'static str>>,
}

impl ser::Error for Error {
    fn custom<T: fmt::Display>(message: T) -> Self {
        Self(message.to_string())
    }
}

struct StructCollector<'a> {
    scope: &'static str,
    key: String,
    seen: Vec<&'static str>,
    fields: &'a mut BTreeMap<String, Vec<&'static str>>,
}

impl SerializeStruct for StructCollector<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        self.seen.push(key);
        value.serialize(FieldCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }

    fn end(self) -> Result<(), Error> {
        self.fields
            .entry(self.key)
            .and_modify(|prev| {
                if self.seen.len() > prev.len() {
                    *prev = self.seen.clone();
                }
            })
            .or_insert(self.seen);
        Ok(())
    }
}

struct WalkCollector<'a> {
    scope: &'static str,
    fields: &'a mut BTreeMap<String, Vec<&'static str>>,
}

impl SerializeSeq for WalkCollector<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Error> {
        value.serialize(FieldCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }

    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl SerializeTuple for WalkCollector<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Error> {
        value.serialize(FieldCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }

    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl SerializeTupleStruct for WalkCollector<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Error> {
        value.serialize(FieldCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }

    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl SerializeTupleVariant for WalkCollector<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Error> {
        value.serialize(FieldCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }

    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl SerializeMap for WalkCollector<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> Result<(), Error> {
        key.serialize(FieldCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }

    fn serialize_value<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Error> {
        value.serialize(FieldCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }

    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl SerializeStructVariant for WalkCollector<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        _key: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        value.serialize(FieldCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }

    fn end(self) -> Result<(), Error> {
        Ok(())
    }
}

impl<'a> Serializer for FieldCollector<'a> {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = WalkCollector<'a>;
    type SerializeTuple = WalkCollector<'a>;
    type SerializeTupleStruct = WalkCollector<'a>;
    type SerializeTupleVariant = WalkCollector<'a>;
    type SerializeMap = WalkCollector<'a>;
    type SerializeStruct = StructCollector<'a>;
    type SerializeStructVariant = WalkCollector<'a>;

    fn serialize_bool(self, _: bool) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_i8(self, _: i8) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_i16(self, _: i16) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_i32(self, _: i32) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_i64(self, _: i64) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_i128(self, _: i128) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_u8(self, _: u8) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_u16(self, _: u16) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_u32(self, _: u32) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_u64(self, _: u64) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_u128(self, _: u128) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_f32(self, _: f32) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_f64(self, _: f64) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_char(self, _: char) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_str(self, _: &str) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_bytes(self, _: &[u8]) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_none(self) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> Result<(), Error> {
        value.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_unit_variant(self, _: &'static str, _: u32, _: &'static str) -> Result<(), Error> {
        Ok(())
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        value.serialize(self)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        value: &T,
    ) -> Result<(), Error> {
        value.serialize(self)
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<WalkCollector<'a>, Error> {
        Ok(WalkCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }
    fn serialize_tuple(self, _: usize) -> Result<WalkCollector<'a>, Error> {
        Ok(WalkCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<WalkCollector<'a>, Error> {
        Ok(WalkCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<WalkCollector<'a>, Error> {
        Ok(WalkCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }
    fn serialize_map(self, _: Option<usize>) -> Result<WalkCollector<'a>, Error> {
        Ok(WalkCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }
    fn serialize_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<StructCollector<'a>, Error> {
        Ok(StructCollector {
            scope: self.scope,
            key: format!("{}::{name}", self.scope),
            seen: Vec::with_capacity(len),
            fields: self.fields,
        })
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<WalkCollector<'a>, Error> {
        Ok(WalkCollector {
            scope: self.scope,
            fields: self.fields,
        })
    }
}

struct Elements<'a> {
    trace: &'a mut Trace,
    formats: std::slice::IterMut<'a, Format>,
}

impl<'de> SeqAccess<'de> for Elements<'_> {
    type Error = Error;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Error> {
        match self.formats.next() {
            Some(format) => seed
                .deserialize(Tracer {
                    trace: &mut *self.trace,
                    format,
                })
                .map(Some),
            None => Ok(None),
        }
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.formats.len())
    }
}

struct Entries<'a> {
    trace: &'a mut Trace,
    entry: Option<(&'a mut Format, &'a mut Format)>,
    value: Option<&'a mut Format>,
}

impl<'de> MapAccess<'de> for Entries<'_> {
    type Error = Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Error> {
        let Some((key, value)) = self.entry.take() else {
            return Ok(None);
        };
        self.value = Some(value);
        seed.deserialize(Tracer {
            trace: &mut *self.trace,
            format: key,
        })
        .map(Some)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, Error> {
        let format = self
            .value
            .take()
            .ok_or_else(|| Error("map value requested before key".to_owned()))?;
        seed.deserialize(Tracer {
            trace: &mut *self.trace,
            format,
        })
    }
}

struct Variant<'a> {
    trace: &'a mut Trace,
    index: usize,
    format: &'a mut VariantFormat,
}

impl<'de> EnumAccess<'de> for Variant<'_> {
    type Error = Error;
    type Variant = Self;

    fn variant_seed<V: DeserializeSeed<'de>>(self, seed: V) -> Result<(V::Value, Self), Error> {
        let index = u32::try_from(self.index).map_err(de::Error::custom)?;
        let value = seed.deserialize(U32Deserializer::<Error>::new(index))?;
        Ok((value, self))
    }
}

impl<'de> VariantAccess<'de> for Variant<'_> {
    type Error = Error;

    fn unit_variant(self) -> Result<(), Error> {
        *self.format = VariantFormat::Unit;
        Ok(())
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, Error> {
        let mut inner = Format::Unknown;
        let value = seed.deserialize(Tracer {
            trace: &mut *self.trace,
            format: &mut inner,
        })?;
        *self.format = VariantFormat::NewType(Box::new(inner));
        Ok(value)
    }

    fn tuple_variant<V: Visitor<'de>>(self, count: usize, visitor: V) -> Result<V::Value, Error> {
        let mut formats: Vec<Format> = (0..count).map(|_| Format::Unknown).collect();
        let value = visitor.visit_seq(Elements {
            trace: &mut *self.trace,
            formats: formats.iter_mut(),
        })?;
        *self.format = VariantFormat::Tuple(formats);
        Ok(value)
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        let mut formats: Vec<Format> = (0..fields.len()).map(|_| Format::Unknown).collect();
        let value = visitor.visit_seq(Elements {
            trace: &mut *self.trace,
            formats: formats.iter_mut(),
        })?;
        *self.format = VariantFormat::Struct(named(fields, formats));
        Ok(value)
    }
}

/// Traces every serialized root type in `opensacred-data`.
fn asset_layout() -> Registry {
    layout_of(|trace| {
        root::<converted::Converted>("converted", trace)?;
        root::<heroes::Heroes>("heroes", trace)?;
        root::<heroes::Hero>("heroes", trace)?;
        root::<luau::Index>("luau", trace)?;
        root::<netscript::NetScript>("netscript", trace)?;
        root::<netscript::Tree>("netscript", trace)?;
        root::<sound::Sound>("sound", trace)?;
        root::<tables::Creature>("tables", trace)?;
        root::<tables::Weapon>("tables", trace)?;
        root::<tables::Item>("tables", trace)?;
        root::<tables::Voices>("tables", trace)?;
        root::<tables::Portraits>("tables", trace)?;
        root::<tables::TypeName>("tables", trace)?;
        root::<tables::UiImage>("tables", trace)?;
        root::<tables::IdleNoises>("tables", trace)?;
        root::<tables::Figure>("tables", trace)?;
        root::<tables::Motion>("tables", trace)?;
        root::<tables::Balance>("tables", trace)?;
        root::<tables::ItemSet>("tables", trace)?;
        root::<tables::WeaponModifier>("tables", trace)?;
        root::<tables::WeaponGroup>("tables", trace)?;
        root::<tables::ArmourSwitch>("tables", trace)?;
        root::<tables::BossDrop>("tables", trace)?;
        root::<tables::Stair>("tables", trace)?;
        root::<tables::Mercenary>("tables", trace)?;
        root::<tables::StartPoint>("tables", trace)?;
        root::<tables::Arts>("tables", trace)?;
        root::<tables::Trigger>("tables", trace)?;
        root::<world::World>("world", trace)?;
        root::<world::Sector>("world", trace)?;
        root::<world::Sprites>("world", trace)
    })
}

/// Formats the traced asset layout and binary format versions as deterministic LF-only RON.
fn snapshot_text(layout: &Registry) -> String {
    let mut text = String::from("(\n    versions: (\n");
    writeln!(
        text,
        "        asset_format: {},",
        converted::ASSET_FORMAT_VERSION
    )
    .expect("write version");
    writeln!(text, "        heroes: {},", heroes::VERSION).expect("write version");
    writeln!(text, "        netscript: {},", netscript::VERSION).expect("write version");
    writeln!(text, "        world_sector: {},", world::SECTOR_VERSION).expect("write version");
    text.push_str("    ),\n    types: {\n");
    for (name, container) in layout {
        let name = ron::to_string(name).expect("write container name");
        let container = ron::to_string(container).expect("write container");
        writeln!(text, "        {name}: {container},").expect("write container line");
    }
    text.push_str("    },\n)\n");
    text
}

fn layouts_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("asset-layouts")
}

#[test]
fn the_asset_layout_matches_the_recorded_version() {
    let actual = snapshot_text(&asset_layout());
    let path = layouts_dir().join(format!("{}.ron", converted::ASSET_FORMAT_VERSION));
    if std::env::var_os("UPDATE_ASSET_LAYOUT").is_some() {
        fs::create_dir_all(layouts_dir()).expect("create asset-layouts/");
        fs::write(&path, &actual).expect("write asset layout snapshot");
        return;
    }
    let expected = fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "missing asset layout snapshot {}: {e}\n\
             Run `UPDATE_ASSET_LAYOUT=1 cargo nextest run -p opensacred-data -E 'test(/layouts::/)'` \
             after bumping ASSET_FORMAT_VERSION in crates/opensacred-data/src/converted.rs.",
            path.display()
        )
    });
    assert!(
        actual == expected,
        "asset schema changed for ASSET_FORMAT_VERSION = {} (differs from {}).\n\
         Bump ASSET_FORMAT_VERSION in crates/opensacred-data/src/converted.rs and regenerate with:\n\
         UPDATE_ASSET_LAYOUT=1 cargo nextest run -p opensacred-data -E 'test(/layouts::/)'",
        converted::ASSET_FORMAT_VERSION,
        path.display()
    );
}

#[test]
fn tracer_detects_field_type_and_variant_changes() {
    use serde::Deserialize;

    #[derive(Serialize, Deserialize)]
    enum KindA {
        Alpha,
        Beta(u32),
    }

    #[derive(Serialize, Deserialize)]
    enum KindB {
        Alpha,
        Beta(u64),
    }

    #[derive(Serialize, Deserialize)]
    struct SampleA {
        id: u32,
        kind: KindA,
    }

    #[derive(Serialize, Deserialize)]
    struct SampleB {
        id: u32,
        kind: KindB,
        extra: Option<String>,
    }

    let a = layout_of(|trace| root::<SampleA>("test", trace));
    let b = layout_of(|trace| root::<SampleB>("test", trace));
    assert_ne!(snapshot_text(&a), snapshot_text(&b));
}
