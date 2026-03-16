// use std::{fs::File, io::{BufRead, BufReader}};

// use jsonite::*;

// #[derive(Debug)]
// struct Record {
//     id: u64,
//     name: String,
//     value: f64,
//     item: SubRecord,
//     maybe_item: Option<SubRecord>,
//     items: Vec<SubRecord>,
// }

// #[derive(Debug)]
// struct SubRecord {
//     id: u64,
//     value: f64,
// }

// impl ArrayStreamDeserialize<Checked> for Record {
//     fn deserialize<I>(it: &mut I) -> <Checked as Mode>::Output<Self>
//     where
//         I: DeserializeIterator<Mode = Checked> {
//         it.begin_object()?;
//         let result = Self{
//             id: it.read_u64()?,
//             name: it.read_string()?,
//             value: it.read_f64()?,
//             item: it.read_object()?,
//             maybe_item: it.read_optional_object()?,
//             items: it.read_array()?,
//         };

//         it.skip_field_name()?;
//         it.read_u64()?;

//         it.end_object()?;

//         Ok(result)
//     }
// }

// impl ArrayStreamDeserialize<Checked> for SubRecord {
//     fn deserialize<I>(it: &mut I) -> <Checked as Mode>::Output<Self>
//     where
//         I: DeserializeIterator<Mode = Checked> {
//         Ok(Self{
//             id: it.read_u64()?,
//             value: it.read_f64()?,
//         })
//     }
// }

// impl ArrayStreamDeserialize<Unchecked> for Record {
//     fn deserialize<I>(it: &mut I) -> <Unchecked as Mode>::Output<Self>
//     where
//         I: DeserializeIterator<Mode = Unchecked> {
//         Self{
//             id: it.read_u64(),
//             name: it.read_string(),
//             value: it.read_f64(),
//             item: it.read_object(),
//             maybe_item: it.read_optional_object(),
//             items: it.read_array(),
//         }
//     }
// }

// impl ArrayStreamDeserialize<Unchecked> for SubRecord {
//     fn deserialize<I>(it: &mut I) -> <Unchecked as Mode>::Output<Self>
//     where
//         I: DeserializeIterator<Mode = Unchecked> {
//         Self{
//             id: it.read_u64(),
//             value: it.read_f64(),
//         }
//     }
// }



use std::{fs::File, io::{BufRead, BufReader}};

use jsonite::*;


#[test]
fn should_deserialize_string_array() {
    let expected = vec![JsonString("abc".into()), JsonString("ab".into()), JsonString("a".into())];
    let json = r#"       [  "abc",  "ab", "a"   ]"#;
    let reader = BufReader::new(json.as_bytes());
    let mut stream = ArrayStream::<_, JsonString, Unchecked>::from_reader(reader);

    for (i, item) in stream.enumerate() {
        let record = item;
        assert_eq!(record.0, expected[i].0);
    }
}

#[test]
fn should_deserialize_u64_array() {
    let json = "       [  1,  2, 3   ]";
    let reader = BufReader::new(json.as_bytes());
    let mut stream = ArrayStream::<_, JsonU64, Unchecked>::from_reader(reader);

    for row in stream {
        let record = row;
        println!("{record:?}");
    }
}