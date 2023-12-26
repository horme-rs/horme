#[macro_use]
extern crate horme;

table! {
    users (id) {
        id -> Integer,
        name -> Text,
        hair_color -> Text,
    }
}

#[derive(Insertable)]
#[horme(table_name = users)]
struct NameAndHairColor<'a> {
    name: &'a str,
    hair_color: &'a str,
}

#[derive(Insertable)]
struct User<'a> {
    id: i32,
    #[horme(embed, serialize_as = SomeType)]
    // to test the compile error, this type doesn't need to exist
    name_and_hair_color: NameAndHairColor<'a>,
}

fn main() {}
