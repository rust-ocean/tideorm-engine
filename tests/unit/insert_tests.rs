use super::*;

#[test]
fn a_zero_or_null_key_is_left_to_the_server() {
    for value in [Value::Int(Some(0)), Value::BigInt(None)] {
        assert!(!is_given(&ValueTuple::One(value.clone())), "{value:?}");
    }
    for value in [Value::Int(Some(-1)), Value::BigUnsigned(Some(7))] {
        assert!(is_given(&ValueTuple::One(value.clone())), "{value:?}");
    }
}
