use std::convert::Infallible;

use js_sys::Uint8Array;
use thiserror::Error;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use wasm_transferable::{Deserialize, DeserializeError, Deserializer, DeserializerInitializationError, Serialize, SerializeResult, Serializer};

wasm_bindgen_test_configure!(run_in_browser);

const BIN_LEN: usize = 6;

#[derive(Debug, Error)]
enum TestDeserializeError {
    #[error("Failed to initialize deserializer: {0}")]
    DeserializerInitialization(#[from] DeserializerInitializationError),
    #[error("Failed to deserialize: {0}")]
    Deserialize(#[from] DeserializeError),
    #[error("Failed to convert JS value to Uint8Array")]
    JsValueType,
}

#[derive(Clone)]
struct TestStruct {
    byte: u8,
    bin: [u8; BIN_LEN],
    value: Uint8Array,
}

impl TestStruct {
    fn assert_eq(lhs: &Self, rhs: &Self) {
        assert_eq!(lhs.byte, rhs.byte);
        assert_eq!(lhs.bin, rhs.bin);
        assert_eq!(lhs.value.to_vec(), rhs.value.to_vec());
    }
}

impl Deserialize<TestDeserializeError> for TestStruct {
    fn deserialize(des: &mut Deserializer) -> Result<Self, TestDeserializeError> {
        Ok(TestStruct {
            byte: des.byte()?,
            bin: des.fixed_binary()?,
            value: des.js_value()?
                .dyn_into().map_err(|_| TestDeserializeError::JsValueType)?,
        })
    }
}

impl Serialize<Infallible> for TestStruct {
    fn serialize(self, ser: &mut Serializer) -> Result<(), Infallible> {
        let Self {
            byte,
            bin,
            value,
        } = self;

        ser.byte(byte);
        ser.fixed_binary(bin);
        ser.js_value(&value);
        ser.transfer(&value);

        Ok(())
    }
}

#[wasm_bindgen_test]
fn test_serialize_and_deserialize() {
    let test_struct = TestStruct {
        byte: 0x3B,
        bin: [0x2B, 0xFA ,0x65, 0xE7, 0x79, 0xF1],
        value: Uint8Array::new_from_slice(&[0x82, 0x31, 0xB4, 0xFA, 0x30, 0xA9]),
    };
    let expected = test_struct.clone();

    let SerializeResult {
        data,
        transfers,
    } = wasm_transferable::serialize(test_struct)
        .unwrap_or_else(|x| match x {});

    assert!(transfers.includes(&expected.value, 0), "'value' not included in transfers");
    
    let deserialized = wasm_transferable::deserialize::<TestStruct, TestDeserializeError>(data)
        .unwrap();

    TestStruct::assert_eq(&expected, &deserialized);
}
