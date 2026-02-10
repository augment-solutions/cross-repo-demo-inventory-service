// @generated automatically by Diesel CLI.

diesel::table! {
    inventory (id) {
        id -> Uuid,
        product_id -> Uuid,
        warehouse_id -> Uuid,
        quantity -> Int4,
        reserved_quantity -> Int4,
        updated_at -> Timestamp,
    }
}

diesel::table! {
    products (id) {
        id -> Uuid,
        sku -> Varchar,
        name -> Varchar,
        description -> Nullable<Text>,
        price -> Numeric,
        created_at -> Timestamp,
        updated_at -> Timestamp,
    }
}

diesel::table! {
    reservations (id) {
        id -> Uuid,
        order_id -> Uuid,
        product_id -> Uuid,
        quantity -> Int4,
        status -> Varchar,
        created_at -> Timestamp,
        expires_at -> Timestamp,
    }
}

diesel::joinable!(inventory -> products (product_id));

diesel::allow_tables_to_appear_in_same_query!(
    inventory,
    products,
    reservations,
);

