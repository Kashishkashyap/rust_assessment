// @generated automatically by Diesel CLI.

diesel::table! {
    articles (id) {
        id -> Int4,
        heading -> Text,
        description -> Text,
        image_url -> Text,
        status -> Text,
        created_at -> Timestamptz,
    }
}
