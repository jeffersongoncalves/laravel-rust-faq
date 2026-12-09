use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("faq_categories", |table| {
            table.id();
            table.json("name");
            table.string("slug").unique();
            table.integer("order").unsigned().default(0);
            table.boolean("is_active").default(true).index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("faqs", |table| {
            table.id();
            table
                .foreign_id("faq_category_id")
                .nullable()
                .references("faq_categories")
                .null_on_delete();
            table.json("question");
            table.json("answer");
            table.integer("order").unsigned().default(0);
            table.boolean("is_active").default(true).index();
            table.timestamps();
        })
        .await?;

    Ok(())
}
