use crate::Signature;
use serde_json::value::RawValue;
use std::collections::BTreeMap;

type Fields<'a> = BTreeMap<String, &'a RawValue>;

fn field<'a>(fields: &Fields<'a>, key: &str) -> Result<&'a str, String> {
    fields
        .get(key)
        .map(|value| value.get())
        .ok_or_else(|| format!("missing field: {key}"))
}

fn notation(raw: &str) -> Result<String, String> {
    let list: Vec<String> = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    list.iter()
        .map(|name| match name.as_str() {
            "i32" => Ok('i'),
            "i64" => Ok('l'),
            _ => Err(format!("invalid integer type: {name:?}")),
        })
        .collect()
}

pub fn from_discovery(bytes: &[u8]) -> Result<BTreeMap<String, Signature>, String> {
    parse(bytes, "functions")
}

pub fn from_version(bytes: &[u8]) -> Result<BTreeMap<String, Signature>, String> {
    parse(bytes, "syscalls")
}

fn parse(bytes: &[u8], key: &str) -> Result<BTreeMap<String, Signature>, String> {
    // Parse only the required fields. RawValue checks and skips JSON values
    // iteratively instead of constructing a recursively nested value tree.
    let envelope: Fields = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let list: Vec<Fields> =
        serde_json::from_str(field(&envelope, key)?).map_err(|e| e.to_string())?;
    let mut result = BTreeMap::new();
    for item in list {
        let name: String =
            serde_json::from_str(field(&item, "name")?).map_err(|e| e.to_string())?;
        let params = notation(field(&item, "params")?)?;
        let results = notation(field(&item, "results")?)?;
        let signature = Signature::new(&params, &results)?;
        if result.insert(name.clone(), signature).is_some() {
            return Err(format!("duplicate syscall: {name}"));
        }
    }
    Ok(result)
}
