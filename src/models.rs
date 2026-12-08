use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// A row in the sample `example_records` table.
#[model]
pub struct ExampleRecord {
    /// The primary key.
    pub id: i64,
    /// The record's name.
    pub name: String,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,
}

/// The factory for [`ExampleRecord`].
#[factory(ExampleRecord)]
pub struct ExampleRecordFactory;

impl ExampleRecordFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ExampleRecord> {
        create!(ExampleRecord { name: fake.sentence() })
    }
}
