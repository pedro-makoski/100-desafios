// @generated automatically by Diesel CLI.

diesel::table! {
    users (id) {
        id -> Uuid,
        name_user -> Text,
        email -> Text,
        born_date -> Nullable<Date>,
    }
}
