use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("url").length(2048).nullable();
            table.text("text").nullable();
            table.timestamps();

            table.index(["created_at", "id"]);
        })
        .await
}
