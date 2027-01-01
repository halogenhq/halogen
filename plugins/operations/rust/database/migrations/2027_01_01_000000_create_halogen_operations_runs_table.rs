use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_operations_runs", |table| {
            table.id();
            // The job's ID or the run's, by which a job that is retried keeps one row.
            table.string("run_id").unique();
            table.string("kind");
            table.string("name");
            table.string("label");
            table.string("connection").nullable();
            table.string("queue").nullable();
            table.integer("attempts").nullable();
            table.string("outcome");
            table.big_integer("duration_ms").nullable();
            table.timestamp("started_at").precision(3).nullable();
            table.timestamp("finished_at").precision(3).nullable();
            table.string("panel").nullable();
            table.string("tenant").nullable();
            table.string("user_id").nullable();
            table.index(["finished_at"]);
            table.index(["kind", "name", "id"]);
        })
        .await
}
