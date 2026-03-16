use std::{fs::File, io::{BufRead, BufReader}};

use jsonite::*;


#[test]
fn should_deserialize_string_array() -> Result<()> {
    let expected = vec![JsonString("abc\"".into()), JsonString("ab".into()), JsonString("a".into())];
    let json = r#"       [  "abc\"",  "ab", "a"   ]"#;
    let reader = BufReader::new(json.as_bytes());
    let stream = ArrayStream::<_, JsonString, Checked>::from_reader(reader)?;

    for (i, item) in stream.enumerate() {
        let record = item?;
        assert_eq!(record.0, expected[i].0);
    }

    Ok(())
}

#[test]
fn should_deserialize_nullable_array() -> Result<()> {
    let expected = vec![JsonU16(1), JsonU16(2), JsonU16(3)];
    let json = "       [  1,  null, 3   ]";
    let reader = BufReader::new(json.as_bytes());
    let mut stream = ArrayStream::<_, JsonU16, Checked>::from_reader(reader).unwrap();

    for (i, item) in stream.enumerate() {
        let record = item?;
        assert_eq!(record.0, expected[i].0);
    }

    Ok(())
}

#[test]
fn should_deserialize_u16_array() -> Result<()> {
    let expected = vec![JsonU16(1), JsonU16(2), JsonU16(3)];
    let json = "       [  1,  2, 3   ]";
    let reader = BufReader::new(json.as_bytes());
    let mut stream = ArrayStream::<_, JsonU16, Checked>::from_reader(reader).unwrap();

    for (i, item) in stream.enumerate() {
        let record = item?;
        assert_eq!(record.0, expected[i].0);
    }

    Ok(())
}

#[test]
fn should_deserialize_u32_array() -> Result<()> {
    let expected = vec![JsonU32(1), JsonU32(2), JsonU32(3)];
    let json = "       [  1,  2, 3   ]";
    let reader = BufReader::new(json.as_bytes());
    let mut stream = ArrayStream::<_, JsonU32, Checked>::from_reader(reader).unwrap();

    for (i, item) in stream.enumerate() {
        let record = item?;
        assert_eq!(record.0, expected[i].0);
    }

    Ok(())
}

#[test]
fn should_deserialize_u64_array() -> Result<()> {
    let expected = vec![JsonU64(1), JsonU64(2), JsonU64(3)];
    let json = "       [  1,  2, 3   ]";
    let reader = BufReader::new(json.as_bytes());
    let mut stream = ArrayStream::<_, JsonU64, Checked>::from_reader(reader).unwrap();

    for (i, item) in stream.enumerate() {
        let record = item?;
        assert_eq!(record.0, expected[i].0);
    }

    Ok(())
}