
use std::io::BufReader;
use jsonite::*;

fn assert_overflow<T>(variant: &str, json: &str)
where
    T: ArrayStreamDeserialize<Checked> + std::fmt::Debug,
{
    let reader = BufReader::new(json.as_bytes());
    let mut stream = ArrayStream::<_, T, Checked>::from_reader(reader)
        .expect("ArrayStream creation should succeed");

    let item = stream.next();

    assert!(
        item.as_ref().is_some_and(|r| r.is_err()),
        "Expected overflow/underflow error for JSON {:?}",
        json
    );

    if let Some(Err(e)) = item {
        match e {
            Error::NumberOverflow { .. } | Error::NumberUnderflow { .. } => {
                println!("{}: Correctly got numeric error: {}", variant, e);
            }
            _ => panic!("{}: Unexpected error type: {}", variant, e),
        }
    }
}

#[test]
fn numeric_overflow_generic() {
    use std::any::type_name;

    let cases: &[(&str, &str)] = &[
        // i8
        ("[128]", type_name::<JsonI8>()),
        ("[-129]", type_name::<JsonI8>()),

        // u8
        ("[256]", type_name::<JsonU8>()),

        // i16
        ("[32768]", type_name::<JsonI16>()),
        ("[-32769]", type_name::<JsonI16>()),

        // u16
        ("[65536]", type_name::<JsonU16>()),

        // i32
        ("[2147483648]", type_name::<JsonI32>()),
        ("[-2147483649]", type_name::<JsonI32>()),

        // u32
        ("[4294967296]", type_name::<JsonU32>()),

        // i64
        ("[9223372036854775808]", type_name::<JsonI64>()),
        ("[-9223372036854775809]", type_name::<JsonI64>()),

        // u64
        ("[18446744073709551616]", type_name::<JsonU64>()),
    ];

    for (json, ty) in cases {
        match *ty {
            "jsonite::primitives::JsonI8" => assert_overflow::<JsonI8>(*ty, json),
            "jsonite::primitives::JsonU8" => assert_overflow::<JsonU8>(*ty, json),
            "jsonite::primitives::JsonI16" => assert_overflow::<JsonI16>(*ty, json),
            "jsonite::primitives::JsonU16" => assert_overflow::<JsonU16>(*ty, json),
            "jsonite::primitives::JsonI32" => assert_overflow::<JsonI32>(*ty, json),
            "jsonite::primitives::JsonU32" => assert_overflow::<JsonU32>(*ty, json),
            "jsonite::primitives::JsonI64" => assert_overflow::<JsonI64>(*ty, json),
            "jsonite::primitives::JsonU64" => assert_overflow::<JsonU64>(*ty, json),
            v => panic!("Unknown type {v}"),
        }
    }
}