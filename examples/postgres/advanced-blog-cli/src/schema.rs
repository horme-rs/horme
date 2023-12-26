// @generated automatically by Horme CLI.

horme::table! {
    comments (id) {
        id -> Int4,
        user_id -> Int4,
        post_id -> Int4,
        body -> Text,
        created_at -> Timestamp,
        updated_at -> Timestamp,
    }
}

horme::table! {
    posts (id) {
        id -> Int4,
        user_id -> Int4,
        title -> Text,
        body -> Text,
        created_at -> Timestamp,
        updated_at -> Timestamp,
        published_at -> Nullable<Timestamp>,
    }
}

horme::table! {
    users (id) {
        id -> Int4,
        username -> Text,
        hashed_password -> Text,
        created_at -> Timestamp,
        updated_at -> Timestamp,
    }
}

horme::joinable!(comments -> posts (post_id));
horme::joinable!(comments -> users (user_id));
horme::joinable!(posts -> users (user_id));

horme::allow_tables_to_appear_in_same_query!(comments, posts, users,);
