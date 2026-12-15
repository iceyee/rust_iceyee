use iceyee_kit::ConstNew;

#[derive(ConstNew)]
pub struct ConfigMq {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

const CONFIG_MQ: ConfigMq = ConfigMq::new();

#[derive(ConstNew)]
struct Tuple(String, u16, bool);

const _: Tuple = Tuple::new();

#[derive(ConstNew)]
struct Unit;

const UNIT: Unit = Unit::new();

#[derive(ConstNew)]
struct Generic<T> {
    items: Vec<T>,
    value: Option<T>,
}

const GENERIC: Generic<u16> = Generic::new();

#[derive(ConstNew)]
struct Inner {
    value: u8,
}

#[derive(ConstNew)]
struct Outer {
    inner: Inner,
}

const OUTER: Outer = Outer::new();

#[test]
fn test_const_new_named_struct() {
    let config: ConfigMq = ConfigMq::new();
    assert!(config.host.is_empty());
    assert_eq!(config.port, 0);
    assert!(config.username.is_empty());
    assert!(config.password.is_empty());
    assert!(CONFIG_MQ.host.is_empty());
    assert_eq!(CONFIG_MQ.port, 0);
}

#[test]
fn test_const_new_other_struct_forms() {
    let tuple: Tuple = Tuple::new();
    assert!(tuple.0.is_empty());
    assert_eq!(tuple.1, 0);
    assert!(!tuple.2);
    let Unit = UNIT;
}

#[test]
fn test_const_new_generic_and_nested_structs() {
    assert!(GENERIC.items.is_empty());
    assert!(GENERIC.value.is_none());
    assert_eq!(OUTER.inner.value, 0);
}
