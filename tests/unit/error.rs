use super::SolythmError;

#[test]
fn index_error_uses_call_site() {
    let err = SolythmError::index_error(7);
    let here = line!();
    let (file, line) = err.location();
    assert!(matches!(err, SolythmError::IndexError(7, _, _)));
    assert!(file.ends_with("error.rs"), "{file}");
    assert_eq!(line, here - 1);
}
