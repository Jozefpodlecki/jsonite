
use std::io::BufReader;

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
