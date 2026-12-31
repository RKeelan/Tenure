//! Compares values with lists that the recorder writes.

use serde_json::{Value, json};

use super::Outcome;
use crate::failure::Failure;

/// A value as the recorder writes it. A list stands for the fields of a type.
pub trait Written {
    fn written(&self) -> Value;
}

impl Written for f64 {
    fn written(&self) -> Value {
        if self.is_finite() {
            json!(self)
        } else if self.is_nan() {
            json!("NaN")
        } else {
            json!(if *self > 0.0 { "Infinity" } else { "-Infinity" })
        }
    }
}

impl Written for usize {
    fn written(&self) -> Value {
        json!(self)
    }
}

impl Written for bool {
    fn written(&self) -> Value {
        json!(u8::from(*self))
    }
}

impl<T: Written + ?Sized> Written for &T {
    fn written(&self) -> Value {
        T::written(self)
    }
}

impl<T: Written> Written for Option<T> {
    fn written(&self) -> Value {
        self.as_ref().map_or(Value::Null, T::written)
    }
}

impl<T: Written> Written for [T] {
    fn written(&self) -> Value {
        self.iter().map(T::written).collect()
    }
}

impl<T: Written> Written for Vec<T> {
    fn written(&self) -> Value {
        self.as_slice().written()
    }
}

impl<T: Written, const N: usize> Written for [T; N] {
    fn written(&self) -> Value {
        self.as_slice().written()
    }
}

macro_rules! written {
    ($type:ty: $($field:ident),+) => {
        impl Written for $type {
            fn written(&self) -> Value {
                let Self { $($field),+ } = self;
                Value::Array(vec![$($field.written()),+])
            }
        }
    };
}
pub(super) use written;

/// The first place where two values differ. Numbers have to be the same to the last bit.
fn difference(found: &Value, recorded: &Value, place: &str) -> Option<String> {
    match (found, recorded) {
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            let mut pairs = a.iter().zip(b).enumerate();
            pairs.find_map(|(i, (a, b))| difference(a, b, &format!("{place}/{i}")))
        }
        (Value::Number(a), Value::Number(b)) => {
            let bits = [a, b].map(|n| n.as_f64().map(f64::to_bits));
            (bits[0] != bits[1]).then(|| format!("{place}: found {a}, recorded {b}"))
        }
        _ => (found != recorded).then(|| format!("{place}: found {found}, recorded {recorded}")),
    }
}

#[track_caller]
pub fn agrees(found: &impl Written, recorded: &Value, what: &str) {
    if let Some(difference) = difference(&found.written(), recorded, "") {
        panic!("{what} {difference}");
    }
}

/// Checks a result, or the type and the message of a failure. Gives the result back.
#[track_caller]
pub fn outcome<T: Written>(
    found: Result<T, impl Into<Failure>>,
    recorded: &Outcome<Value>,
    what: &str,
) -> Option<T> {
    match (found, recorded) {
        (Ok(found), Outcome::Result { result }) => {
            agrees(&found, result, what);
            Some(found)
        }
        (Ok(_), Outcome::Error { error, .. }) => panic!("{what}: expected {error:?}"),
        (Err(failure), _) => {
            let found: Outcome<Value> = Err(failure.into()).into();
            assert_eq!(&found, recorded, "{what}");
            None
        }
    }
}

/// A hash of a value, which the recorder works out in the same way
pub fn digest(value: &Value) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325;
    mix(&mut hash, value);
    format!("{hash:x}")
}

fn mix(hash: &mut u64, value: &Value) {
    let mut add = |n: f64| {
        *hash = (*hash ^ n.to_bits()).wrapping_mul(0x0100_0000_01b3);
        *hash ^= *hash >> 32;
    };
    match value {
        Value::Null => add(-1.0),
        Value::Number(n) => add(n.as_f64().expect("a number that JavaScript has")),
        Value::String(text) => {
            add(text.len() as f64);
            text.bytes().for_each(|byte| add(f64::from(byte)));
        }
        Value::Array(items) => {
            add(items.len() as f64);
            items.iter().for_each(|item| mix(hash, item));
        }
        Value::Bool(_) | Value::Object(_) => panic!("a value that isn't recorded"),
    }
}
