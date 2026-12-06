#![cfg(all(feature = "derive", feature = "std-ext"))]

use std::convert::Infallible;

use thiserror::Error;
use wasm_bindgen_test::*;
use wasm_transferable::{DeserializeError, DeserializerInitializationError, Transferable};

wasm_bindgen_test_configure!(run_in_browser);

#[derive(Debug, Error)]
enum Error {
    #[error(transparent)]
    DeserializerInitialization(#[from] DeserializerInitializationError),
    #[error(transparent)]
    Deserialize(#[from] DeserializeError),
}

#[derive(Clone, Debug, PartialEq, Transferable)]
#[transferable(ser)]
#[transferable(des(where_error(From<DeserializeError>)))]
struct TestStruct {
    num: i32,
    option: Option<u8>,
    vec: Vec<u8>,
}

#[derive(Transferable)]
#[transferable(ser, des)]
struct EmptyStruct;

#[wasm_bindgen_test]
fn test_derive() {
    let value = TestStruct {
        num: 892757956,
        option: Some(79),
        vec: vec![39, 84, 38, 93, 40, 9],
    };

    let serialize_result = wasm_transferable::serialize::<_, Infallible>(value.clone())
        .unwrap_or_else(|x| match x {});

    let deserialized = wasm_transferable::deserialize::<TestStruct, Error>(serialize_result.data)
        .unwrap();

    assert_eq!(value, deserialized);
}

#[wasm_bindgen_test]
fn test_empty_struct() {
    let serialize_result = wasm_transferable::serialize::<_, Infallible>(EmptyStruct)
        .unwrap_or_else(|x| match x {});

    let _: EmptyStruct = wasm_transferable::deserialize::<_, Error>(serialize_result.data)
        .unwrap();
}

#[wasm_bindgen_test]
fn test_derive_ui() {
    trybuild::TestCases::new()
        .compile_fail("tests/derive/ui/*.rs");
}
