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
