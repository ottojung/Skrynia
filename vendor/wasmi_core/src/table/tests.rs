use crate::{RefType, TableType};

fn table_type(element: RefType, minimum: u32, maximum: impl Into<Option<u32>>) -> TableType {
    TableType::new(element, minimum, maximum.into())
}

#[test]
fn subtyping_works() {
    assert!(!table_type(RefType::Func, 0, 1).is_subtype_of(&table_type(RefType::Extern, 0, 1)));
    assert!(table_type(RefType::Func, 0, 1).is_subtype_of(&table_type(RefType::Func, 0, 1)));
    assert!(table_type(RefType::Func, 0, 1).is_subtype_of(&table_type(RefType::Func, 0, 2)));
    assert!(!table_type(RefType::Func, 0, 2).is_subtype_of(&table_type(RefType::Func, 0, 1)));
    assert!(table_type(RefType::Func, 2, None).is_subtype_of(&table_type(RefType::Func, 1, None)));
    assert!(table_type(RefType::Func, 0, None).is_subtype_of(&table_type(RefType::Func, 0, None)));
    assert!(table_type(RefType::Func, 0, 1).is_subtype_of(&table_type(RefType::Func, 0, None)));
    assert!(!table_type(RefType::Func, 0, None).is_subtype_of(&table_type(RefType::Func, 0, 1)));
}

#[cfg(target_pointer_width = "64")]
#[test]
fn raw_ref_above_u32_roundtrips_through_table() {
    use crate::{RawRef, ResourceLimiterRef, TypedRawRef, table::Table};

    let ty = table_type(RefType::Func, 2, None);
    let value = RawRef::from((u32::MAX as usize) + 1);
    let mut limiter = ResourceLimiterRef::default();
    let mut table = Table::new(
        ty,
        TypedRawRef::new(RawRef::null(), RefType::Func),
        &mut limiter,
    )
    .unwrap();
    table.set_raw(1, value).unwrap();
    assert_eq!(
        usize::from(table.get(1).unwrap().raw()),
        usize::from(value)
    );
    assert!(table.get(0).unwrap().raw().is_null());
}
