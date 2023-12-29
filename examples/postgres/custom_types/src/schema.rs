// @generated automatically by Horme CLI.

pub mod sql_types {
    #[derive(horme::sql_types::SqlType)]
    #[horme(postgres_type(name = "language"))]
    pub struct Language;
}

horme::table! {
    use horme::sql_types::*;
    use super::sql_types::Language;

    translations (word_id, translation_id) {
        word_id -> Int4,
        translation_id -> Int4,
        language -> Language,
    }
}
