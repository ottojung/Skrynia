use crate::{BlockFuel, BranchOffset, Encode, Encoder, MemoryAddr, OpCode};

struct VecEncoder(alloc::vec::Vec<u8>);

impl Encoder for VecEncoder {
    type Pos = ();
    type Error = ();

    fn write_bytes(&mut self, bytes: &[u8]) -> Result<Self::Pos, Self::Error> {
        self.0.extend_from_slice(bytes);
        Ok(())
    }

    fn encode_op_code(&mut self, _code: OpCode) -> Result<Self::Pos, Self::Error> {
        Ok(())
    }

    fn branch_offset(&mut self, _pos: Self::Pos, _offset: BranchOffset) -> Result<(), Self::Error> {
        Ok(())
    }

    fn block_fuel(&mut self, _pos: Self::Pos, _fuel: BlockFuel) -> Result<(), Self::Error> {
        Ok(())
    }
}

#[test]
fn memory_addr_roundtrips_the_full_u32_index_space() {
    use crate::Decode;
    for value in [0, u32::from(u16::MAX), u32::from(u16::MAX) + 1, u32::MAX] {
        let mut encoder = VecEncoder(alloc::vec::Vec::new());
        MemoryAddr::from(value).encode(&mut encoder).unwrap();
        assert_eq!(encoder.0.len(), core::mem::size_of::<u32>());
        let mut bytes = encoder.0.as_slice();
        let decoded = MemoryAddr::decode(&mut bytes).unwrap();
        assert!(bytes.is_empty());
        assert_eq!(u32::from(decoded), value);
    }
}

#[test]
fn branch_offset_and_branch_table_target_use_host_width() {
    use crate::{BranchTableTarget, Decode, Slot, SlotSpan};
    for value in [isize::MIN, -1, 0, 1, isize::MAX] {
        let offset = BranchOffset::from(value);
        let mut encoder = VecEncoder(alloc::vec::Vec::new());
        offset.encode(&mut encoder).unwrap();
        assert_eq!(encoder.0.len(), BranchOffset::ENCODED_SIZE);
        let mut bytes = encoder.0.as_slice();
        assert_eq!(
            isize::from(BranchOffset::decode(&mut bytes).unwrap()),
            value
        );
        assert!(bytes.is_empty());

        let results = SlotSpan::new(Slot::from(5usize));
        encoder.0.clear();
        BranchTableTarget::new(results, offset)
            .encode(&mut encoder)
            .unwrap();
        assert_eq!(encoder.0.len(), BranchTableTarget::ENCODED_SIZE);
        let mut bytes = encoder.0.as_slice();
        let target = BranchTableTarget::decode(&mut bytes).unwrap();
        assert_eq!(target.results, results);
        assert_eq!(isize::from(target.offset), value);
        assert!(bytes.is_empty());
    }
}

#[test]
fn func_type_roundtrips_host_sized_indices() {
    use crate::{Decode, FuncType};
    let mut values = alloc::vec![0, 1, u32::MAX as usize, usize::MAX];
    if let Some(above_u32) = (u32::MAX as usize).checked_add(1) {
        values.push(above_u32);
    }
    for value in values {
        let mut encoder = VecEncoder(alloc::vec::Vec::new());
        FuncType::from(value).encode(&mut encoder).unwrap();
        let mut bytes = encoder.0.as_slice();
        let decoded = FuncType::decode(&mut bytes).unwrap();
        assert!(bytes.is_empty());
        assert_eq!(usize::from(decoded), value);
    }
}
