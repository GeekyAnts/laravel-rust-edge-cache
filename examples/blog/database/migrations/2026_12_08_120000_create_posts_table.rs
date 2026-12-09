use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.string("slug").unique();
            table.string("title");
            table.text("excerpt");
            table.long_text("body");
            table.timestamp("published_at").nullable().index();
            table.timestamps();
        })
        .await
}
