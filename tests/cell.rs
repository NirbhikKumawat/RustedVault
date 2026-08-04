use RustedVault::cell::Cell;
use RustedVault::cell_type::CellType;
use RustedVault::value_type::ValueType;

#[test]
fn test_cell_i64() {
    let original = 42_i64;
    let cell = Cell::new(CellType::TypeI64(original));
    let mut buffer = Vec::new();
    cell.encode(&mut buffer);
    assert_eq!(buffer.len(), 8);

    let expected = ValueType::TypeI64;
    let (decoded, left) = Cell::decode(&expected, buffer).unwrap();

    if let CellType::TypeI64(val) = decoded.value {
        assert_eq!(val, original);
    } else {
        panic!("Decoded into wrong CellType");
    }
    assert!(left.is_empty(), "Expected empty leftover buffer");
}

#[test]
fn test_cell_string() {
    let original = "hello database".to_string();
    let cell = Cell::new(CellType::TypeStr(original.clone()));

    let mut buffer = Vec::new();
    cell.encode(&mut buffer);

    assert_eq!(buffer.len(), 18);

    let expected = ValueType::TypeStr;
    let (decoded, left) = Cell::decode(&expected, buffer).unwrap();
    if let CellType::TypeStr(val) = decoded.value {
        assert_eq!(val, original);
    } else {
        panic!("Decoded into wrong CellType");
    }
    assert!(left.is_empty(), "Expected empty leftover buffer");
}
