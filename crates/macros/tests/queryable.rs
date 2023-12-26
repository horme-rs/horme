use horme::dsl::sql;
use horme::sql_types::Integer;
use horme::*;

use crate::helpers::connection;

#[test]
fn named_struct_definition() {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Queryable)]
    struct MyStruct {
        foo: i32,
        bar: i32,
    }

    let conn = &mut connection();
    let data = select(sql::<(Integer, Integer)>("1, 2")).get_result(conn);
    assert_eq!(Ok(MyStruct { foo: 1, bar: 2 }), data);
}

#[test]
fn tuple_struct() {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Queryable)]
    struct MyStruct(
        #[horme(column_name = foo)] i32,
        #[horme(column_name = bar)] i32,
    );

    let conn = &mut connection();
    let data = select(sql::<(Integer, Integer)>("1, 2")).get_result(conn);
    assert_eq!(Ok(MyStruct(1, 2)), data);
}

#[test]
fn tuple_struct_without_column_name_annotations() {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Queryable)]
    struct MyStruct(i32, i32);

    let conn = &mut connection();
    let data = select(sql::<(Integer, Integer)>("1, 2")).get_result(conn);
    assert_eq!(Ok(MyStruct(1, 2)), data);
}

#[test]
fn multiple_tables() {
    #[derive(Debug, Clone, PartialEq, Eq, Queryable)]
    #[horme(table_name = users)]
    #[horme(table_name = users_)]
    struct NewUser {
        name: String,
        hair_color: String,
    }

    let conn = &mut connection();
    let data = select(sql::<(horme::sql_types::Text, horme::sql_types::Text)>(
        "'red', 'red'",
    ))
    .get_result(conn);
    assert_eq!(
        Ok(NewUser {
            name: "red".to_string(),
            hair_color: "red".to_string()
        }),
        data
    );
}
