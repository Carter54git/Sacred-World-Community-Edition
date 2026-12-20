//! The tracer of the saves' layouts (#4097): a `Deserializer` that drives a saved type's own
//! `Deserialize` through every field and every enum's variant, round by round, and records what it
//! asks for as `serde-reflection`'s formats. `serde-reflection`'s own tracer leaves the lists, maps
//! and `Option`s whose format it knows already empty, so that an enum within one is traced in its
//! first variant alone; this one leaves them empty only within a type that is within itself.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::de::value::U32Deserializer;
use serde::de::{
    self, DeserializeOwned, DeserializeSeed, Deserializer, EnumAccess, MapAccess, SeqAccess,
    VariantAccess, Visitor,
};
use serde_reflection::{ContainerFormat, Format, FormatHolder, Named, Registry, VariantFormat};

/// What a trace fails for: a type that it cannot trace, or two saved types of one name.
#[derive(Debug)]
pub(super) struct Error(String);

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

/// A trace's state: the containers traced by their names, and each enum's variants traced.
#[derive(Default)]
pub(super) struct Trace {
    layout: Registry,
    variants: BTreeMap<&'static str, Variants>,
    /// The containers being traced, outermost first.
    within: Vec<&'static str>,
}

/// An enum's variants: how many it has, the one that it takes next, and those traced.
struct Variants {
    count: usize,
    next: usize,
    traced: BTreeSet<usize>,
}

impl Trace {
    /// Whether a type is being traced within itself, where the lists, maps and `Option`s are left
    /// empty so that the trace ends.
    fn recursing(&self) -> bool {
        let mut seen = BTreeSet::new();
        self.within.iter().any(|name| !seen.insert(*name))
    }

    /// The variant that the enum `name` of `count` variants takes: each in turn as it is traced,
    /// and the first within itself.
    fn variant(&mut self, name: &'static str, count: usize) -> usize {
        let recursing = self.within.contains(&name);
        let variants = self.variants.entry(name).or_insert_with(|| Variants {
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

    /// The enums traced in part.
    fn in_part(&self) -> Vec<&'static str> {
        let in_part = self.variants.iter();
        in_part
            .filter(|(_, variants)| variants.traced.len() < variants.count)
            .map(|(name, _)| *name)
            .collect()
    }

    /// A container traced, merged into the layout with what the other traces of its name found.
    fn record(&mut self, name: &'static str, container: ContainerFormat) -> Result<(), Error> {
        match self.layout.entry(name.to_owned()) {
            Entry::Vacant(entry) => {
                entry.insert(container);
                Ok(())
            }
            Entry::Occupied(mut entry) => entry.get_mut().unify(container).map_err(|e| {
                Error(format!(
                    "two saved types are named {name}: give one a name of its own by \
                     #[serde(rename = \"…\")] ({e})"
                ))
            }),
        }
    }
}

/// The rounds of tracing within which every enum's variants are traced.
const ROUNDS: usize = 10_000;

/// The type `T` traced once, a root of the layout.
pub(super) fn root<T: DeserializeOwned>(trace: &mut Trace) -> Result<(), Error> {
    let mut format = Format::unknown();
    T::deserialize(Tracer {
        trace,
        format: &mut format,
    })
    .map(|_| ())
}

/// The layout of the types that `roots` traces, traced round by round until every enum's
/// variants are, and so every type that one of them holds. An enum met only within itself, which
/// takes its first variant there, is traced in part, and fails it after [`ROUNDS`] rounds.
pub(super) fn layout_of(roots: impl Fn(&mut Trace) -> Result<(), Error>) -> Registry {
    let mut trace = Trace::default();
    for _ in 0..ROUNDS {
        roots(&mut trace).unwrap_or_else(|e| panic!("tracing the saves' layout: {e}"));
        if trace.in_part().is_empty() {
            break;
        }
    }
    let in_part = trace.in_part();
    assert!(
        in_part.is_empty(),
        "the enums {in_part:?} are traced in part"
    );
    let mut layout = trace.layout;
    for (name, container) in &mut layout {
        container
            .normalize()
            .unwrap_or_else(|e| panic!("{name} is traced in part: {e}"));
    }
    layout
}

/// A `Deserializer` that traces the type that drives it into `format`.
struct Tracer<'a> {
    trace: &'a mut Trace,
    format: &'a mut Format,
}

impl Tracer<'_> {
    /// A container's fields or elements traced in order, each into its format.
    fn elements<'de, V: Visitor<'de>>(
        &mut self,
        count: usize,
        visitor: V,
    ) -> Result<(V::Value, Vec<Format>), Error> {
        let mut formats: Vec<Format> = (0..count).map(|_| Format::unknown()).collect();
        let value = visitor.visit_seq(Elements {
            trace: &mut *self.trace,
            formats: formats.iter_mut(),
        })?;
        Ok((value, formats))
    }

    /// A container named `name` traced: `inner` traces its content within it, then the container
    /// is recorded and the format names it.
    fn container<T>(
        self,
        name: &'static str,
        inner: impl FnOnce(&mut Self) -> Result<(T, ContainerFormat), Error>,
    ) -> Result<T, Error> {
        let mut this = self;
        this.trace.within.push(name);
        let traced = inner(&mut this);
        this.trace.within.pop();
        let (value, container) = traced?;
        this.trace.record(name, container)?;
        *this.format = Format::TypeName(name.to_owned());
        Ok(value)
    }
}

/// The fields of a structure or a variant named, in order.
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
        deserialize_bool: Bool, visit_bool(false);
        deserialize_i8: I8, visit_i8(0);
        deserialize_i16: I16, visit_i16(0);
        deserialize_i32: I32, visit_i32(0);
        deserialize_i64: I64, visit_i64(0);
        deserialize_i128: I128, visit_i128(0);
        deserialize_u8: U8, visit_u8(0);
        deserialize_u16: U16, visit_u16(0);
        deserialize_u32: U32, visit_u32(0);
        deserialize_u64: U64, visit_u64(0);
        deserialize_u128: U128, visit_u128(0);
        deserialize_f32: F32, visit_f32(0.0);
        deserialize_f64: F64, visit_f64(0.0);
        deserialize_char: Char, visit_char('a');
        deserialize_str: Str, visit_str("");
        deserialize_string: Str, visit_str("");
        deserialize_bytes: Bytes, visit_bytes(&[]);
        deserialize_byte_buf: Bytes, visit_bytes(&[]);
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        *self.format = Format::Unit;
        visitor.visit_unit()
    }

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error(
            "a type that reads itself by deserialize_any cannot be traced".to_owned(),
        ))
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let mut inner = Format::unknown();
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
        self.container(name, |_| {
            Ok((visitor.visit_unit()?, ContainerFormat::UnitStruct))
        })
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.container(name, |this| {
            let mut inner = Format::unknown();
            let value = visitor.visit_newtype_struct(Tracer {
                trace: &mut *this.trace,
                format: &mut inner,
            })?;
            Ok((value, ContainerFormat::NewTypeStruct(Box::new(inner))))
        })
    }

    fn deserialize_seq<V: Visitor<'de>>(mut self, visitor: V) -> Result<V::Value, Error> {
        let count = usize::from(!self.trace.recursing());
        let (value, mut formats) = self.elements(count, visitor)?;
        let element = formats.pop().unwrap_or_else(Format::unknown);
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
            Ok((value, ContainerFormat::TupleStruct(formats)))
        })
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let (mut key, mut value) = (Format::unknown(), Format::unknown());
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
        self.container(name, |this| {
            let (value, formats) = this.elements(fields.len(), visitor)?;
            Ok((value, ContainerFormat::Struct(named(fields, formats))))
        })
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        let index = self.trace.variant(name, variants.len());
        self.container(name, |this| {
            let mut format = VariantFormat::unknown();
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
            Ok((
                value,
                ContainerFormat::Enum(BTreeMap::from([(index32, variant)])),
            ))
        })
    }

    fn deserialize_identifier<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(Error(
            "an identifier outside an enum cannot be traced".to_owned(),
        ))
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_unit()
    }

    fn is_human_readable(&self) -> bool {
        // As RON is, which writes the saves.
        true
    }
}

/// A container's fields or elements, each traced into its format.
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

/// A map's one entry, its key and its value each traced into its format; none within a type that
/// is within itself.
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
            .ok_or_else(|| Error("a map's value asked before its key".to_owned()))?;
        seed.deserialize(Tracer {
            trace: &mut *self.trace,
            format,
        })
    }
}

/// An enum's variant of the round, traced into its format.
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
        let mut inner = Format::unknown();
        let value = seed.deserialize(Tracer {
            trace: &mut *self.trace,
            format: &mut inner,
        })?;
        *self.format = VariantFormat::NewType(Box::new(inner));
        Ok(value)
    }

    fn tuple_variant<V: Visitor<'de>>(self, count: usize, visitor: V) -> Result<V::Value, Error> {
        let mut formats: Vec<Format> = (0..count).map(|_| Format::unknown()).collect();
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
        let mut formats: Vec<Format> = (0..fields.len()).map(|_| Format::unknown()).collect();
        let value = visitor.visit_seq(Elements {
            trace: &mut *self.trace,
            formats: formats.iter_mut(),
        })?;
        *self.format = VariantFormat::Struct(named(fields, formats));
        Ok(value)
    }
}
