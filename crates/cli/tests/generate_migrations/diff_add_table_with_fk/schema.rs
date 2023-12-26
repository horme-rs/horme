horme::table! {
    users {
        id -> Integer,
        name -> Text,
    }
}

horme::table! {
    posts {
        id -> Integer,
        title -> Text,
        body -> Nullable<Text>,
        user_id -> Integer,
    }
}

horme::joinable!(posts -> users (user_id));
