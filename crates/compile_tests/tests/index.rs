#[cfg(feature = "postgres")]
#[test]
fn test_array_index() {
    use horme::dsl::array_append;
    use horme::sql_types::{Array, Integer};
    use horme::{PgArrayExpressionMethods, RunQueryDsl};
    let connection = &mut crate::schema::connection();
    let result = horme::select(array_append::<Array<_>, Integer, _, _>(vec![1, 2, 3], 4).index(4))
        .get_result::<i32>(connection)
        .unwrap();

    assert_eq!(4, result);
}
