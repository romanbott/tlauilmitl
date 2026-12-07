use super::{DecodeError, JsonPath};

#[test]
fn json_path_displays_keys_and_indices() {
    let path = JsonPath::root().key("objetos").index(0).key("radio");

    assert_eq!(path.to_string(), "$.objetos[0].radio");
}

#[test]
fn wrong_type_error_displays_path_and_types() {
    let error = DecodeError::WrongType {
        path: JsonPath::root().key("ancho"),
        expected: "integer",
        found: "string",
    };

    assert_eq!(error.to_string(), "$.ancho: expected integer, found string");
}

#[test]
fn missing_field_error_uses_parent_path() {
    let error = DecodeError::MissingField {
        path: JsonPath::root(),
        field: "camara",
    };

    assert_eq!(error.path().unwrap().to_string(), "$");
    assert_eq!(error.to_string(), "$: missing required field 'camara'");
}
