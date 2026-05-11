//! Convert a [`cadra_core::ScalarValue`] into a [`sea_query::Value`].

use cadra_core::ScalarValue;
use sea_query::Value;

/// Map a Cadra [`ScalarValue`] to a sea_query [`Value`].
///
/// Strings remain strings — the database driver coerces to the target column type at
/// query execution time. UUIDs and DateTimes use their native sea_query representation
/// when the corresponding sea_query features are enabled.
pub fn scalar_to_value(s: &ScalarValue) -> Value {
    match s {
        ScalarValue::Null => Value::String(None),
        ScalarValue::Bool(b) => Value::Bool(Some(*b)),
        ScalarValue::Int(i) => Value::BigInt(Some(*i)),
        ScalarValue::Float(f) => Value::Double(Some(*f)),
        ScalarValue::String(s) => Value::String(Some(Box::new(s.clone()))),
        ScalarValue::DateTime(d) => Value::ChronoDateTimeUtc(Some(Box::new(*d))),
        ScalarValue::Uuid(u) => Value::Uuid(Some(Box::new(*u))),
        // Lists handled at the call site (only valid for `In` operator).
        ScalarValue::List(_) => Value::String(None),
    }
}
