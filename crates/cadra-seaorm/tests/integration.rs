//! End-to-end: filter, sort, limit on an in-memory SQLite database.

use cadra_core::{ApiResource, FieldType, ResourceField, ResourceMetadata};
use cadra_seaorm::{apply_query, list_paginated, CadraEntity};
use sea_orm::entity::prelude::*;
use sea_orm::{ConnectOptions, Database, DatabaseConnection, EntityTrait, Schema};
use serde::Serialize;

mod user_entity {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "users")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub email: String,
        pub status: String,
        pub created_at: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

#[derive(Serialize)]
pub struct UserResource;

static USER_FIELDS: &[ResourceField] = &[
    ResourceField {
        name: "id",
        ty: FieldType::Int,
        filterable: true,
        sortable: true,
        expandable: false,
        includable: false,
        relation: None,
    },
    ResourceField {
        name: "email",
        ty: FieldType::String,
        filterable: true,
        sortable: true,
        expandable: false,
        includable: false,
        relation: None,
    },
    ResourceField {
        name: "status",
        ty: FieldType::String,
        filterable: true,
        sortable: false,
        expandable: false,
        includable: false,
        relation: None,
    },
    ResourceField {
        name: "created_at",
        ty: FieldType::String,
        filterable: true,
        sortable: true,
        expandable: false,
        includable: false,
        relation: None,
    },
];
static USER_META: ResourceMetadata =
    ResourceMetadata { name: "user", object: "user", prefix: "usr", id_field: "id", fields: USER_FIELDS };
impl ApiResource for UserResource {
    const OBJECT: &'static str = "user";
    const PREFIX: &'static str = "usr";
    fn metadata() -> &'static ResourceMetadata {
        &USER_META
    }
}

impl CadraEntity for user_entity::Entity {
    type Resource = UserResource;
    fn column_for(field: &str) -> Option<Self::Column> {
        Some(match field {
            "id" => user_entity::Column::Id,
            "email" => user_entity::Column::Email,
            "status" => user_entity::Column::Status,
            "created_at" => user_entity::Column::CreatedAt,
            _ => return None,
        })
    }
}

async fn setup() -> DatabaseConnection {
    let mut opt = ConnectOptions::new("sqlite::memory:".to_owned());
    opt.max_connections(1).min_connections(1);
    let db = Database::connect(opt).await.unwrap();
    let backend = db.get_database_backend();
    let schema = Schema::new(backend);
    let stmt = backend.build(schema.create_table_from_entity(user_entity::Entity).if_not_exists());
    db.execute(stmt).await.unwrap();

    for (i, (email, status, ts)) in [
        ("a@b.com", "active", "2026-01-01"),
        ("c@d.com", "pending", "2026-02-01"),
        ("e@f.com", "active", "2026-03-01"),
        ("g@h.com", "banned", "2026-04-01"),
    ]
    .iter()
    .enumerate()
    {
        use sea_orm::ActiveValue::Set;
        let row = user_entity::ActiveModel {
            id: Set((i as i64) + 1),
            email: Set((*email).to_owned()),
            status: Set((*status).to_owned()),
            created_at: Set((*ts).to_owned()),
        };
        EntityTrait::insert(row).exec(&db).await.unwrap();
    }
    db
}

fn parse_and_validate(query: &str) -> cadra_core::ValidQueryAst {
    let pairs: Vec<(String, String)> = serde_urlencoded::from_str(query).unwrap();
    let ast = cadra_core::parse_query(pairs).unwrap();
    ast.validate(UserResource::metadata()).unwrap()
}

#[tokio::test]
async fn filter_eq() {
    let db = setup().await;
    let valid = parse_and_validate("email[eq]=c@d.com");
    let select = apply_query(user_entity::Entity::find(), &valid).unwrap();
    let page = list_paginated(select, &valid, &db).await.unwrap();
    assert_eq!(page.data.len(), 1);
    assert_eq!(page.data[0].email, "c@d.com");
}

#[tokio::test]
async fn filter_in() {
    let db = setup().await;
    let valid = parse_and_validate("status[in]=active,pending");
    let select = apply_query(user_entity::Entity::find(), &valid).unwrap();
    let page = list_paginated(select, &valid, &db).await.unwrap();
    assert_eq!(page.data.len(), 3);
}

#[tokio::test]
async fn filter_contains() {
    let db = setup().await;
    let valid = parse_and_validate("email[contains]=@d.com");
    let select = apply_query(user_entity::Entity::find(), &valid).unwrap();
    let page = list_paginated(select, &valid, &db).await.unwrap();
    assert_eq!(page.data.len(), 1);
}

#[tokio::test]
async fn sort_desc() {
    let db = setup().await;
    let valid = parse_and_validate("sort=-created_at");
    let select = apply_query(user_entity::Entity::find(), &valid).unwrap();
    let page = list_paginated(select, &valid, &db).await.unwrap();
    assert_eq!(page.data.len(), 4);
    assert_eq!(page.data[0].created_at, "2026-04-01");
    assert_eq!(page.data[3].created_at, "2026-01-01");
}

#[tokio::test]
async fn limit_and_has_more() {
    let db = setup().await;
    let valid = parse_and_validate("sort=id&limit=2");
    let select = apply_query(user_entity::Entity::find(), &valid).unwrap();
    let page = list_paginated(select, &valid, &db).await.unwrap();
    assert_eq!(page.data.len(), 2);
    assert!(page.has_more);
}

#[tokio::test]
async fn limit_no_more_when_exhausted() {
    let db = setup().await;
    let valid = parse_and_validate("limit=10");
    let select = apply_query(user_entity::Entity::find(), &valid).unwrap();
    let page = list_paginated(select, &valid, &db).await.unwrap();
    assert_eq!(page.data.len(), 4);
    assert!(!page.has_more);
}
