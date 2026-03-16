use jsonite::*;

#[derive(Debug)]
struct Record {
    id: u64,
    name: String,
    value: f64,
    flag: bool,
    item: SubRecord,
    maybe_item: Option<SubRecord>,
    items: Vec<SubRecord>,
}

#[derive(Debug)]
struct SubRecord {
    id: u64,
    value: f64,
}

impl ArrayStreamDeserialize<Checked> for Record {
    fn deserialize<I>(it: &mut I) -> <Checked as Mode>::Output<Self>
    where
        I: DeserializeIterator<Mode = Checked> {
        it.begin_object()?;
        let result = Self{
            id: it.read_u64()?,
            name: it.read_string()?,
            value: it.read_f64()?,
            flag: it.read_bool()?,
            item: it.read_object()?,
            maybe_item: it.read_optional_object()?,
            items: it.read_array()?,
        };

        it.skip_field_name()?;
        it.read_u64()?;

        it.end_object()?;

        Ok(result)
    }
}

impl ArrayStreamDeserialize<Checked> for SubRecord {
    fn deserialize<I>(it: &mut I) -> <Checked as Mode>::Output<Self>
    where
        I: DeserializeIterator<Mode = Checked> {
        Ok(Self{
            id: it.read_u64()?,
            value: it.read_f64()?,
        })
    }
}

