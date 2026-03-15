use std::{fs::File, io::{BufRead, BufReader}};

use jsonite::*;


#[test]
fn should_deserialize_string_array() {
    let json = r#"       [  "abc",  "ab", "a"   ]"#;
    let reader = BufReader::new(json.as_bytes());
    let mut stream = ArrayStream::<_, JsonString, Checked>::from_reader(reader).unwrap();

    for row in stream {
        let record = row.unwrap();
        println!("{record:?}");
    }
}

#[test]
fn should_deserialize_u64_array() {
    let json = "       [  1,  2, 3   ]";
    let reader = BufReader::new(json.as_bytes());
    let mut stream = ArrayStream::<_, JsonU64, Checked>::from_reader(reader).unwrap();

    for row in stream {
        let record = row.unwrap();
        println!("{record:?}");
    }
}