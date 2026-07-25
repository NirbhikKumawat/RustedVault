use RustedVault::cell::{Cell, CellType};

#[test]
fn test_cell_i64() {
    let original = 42_i64;
    let cell = Cell::new(CellType::TypeI64(original));
    let mut buffer = Vec::new();
    cell.encode(&mut buffer);
    assert_eq!(buffer.len(),8);

    let expected = CellType::TypeI64(0);
    let (decoded,left) = Cell::decode(&expected, buffer).unwrap();

    if let CellType::TypeI64(val) = decoded.value {
        assert_eq!(val,original);
    }else{
        panic!("Decoded into wrong CellType");
    }
    assert!(left.is_empty(),"Expected empty leftover buffer");
}

#[test]
fn test_cell_string() {
    let original = "hello database".to_string();
    let cell = Cell::new(CellType::TypeStr(original.clone()));

    let mut buffer = Vec::new();
    cell.encode(&mut buffer);

    assert_eq!(buffer.len(),18);

    let expected = CellType::TypeStr(String::from(""));
    let (decoded,left) = Cell::decode(&expected, buffer).unwrap();
    if let CellType::TypeStr(val) = decoded.value {
        assert_eq!(val,original);
    }else{
        panic!("Decoded into wrong CellType");
    }
    assert!(left.is_empty(),"Expected empty leftover buffer");
}

