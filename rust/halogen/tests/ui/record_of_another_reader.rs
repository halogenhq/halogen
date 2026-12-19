use halogen::macro_support::{PageReader, ProgramReader, ResourceReads, Seen};

// What the HTTP API, the MCP server and the assistant answer, without what their access keeps out.
fn answer(record: Seen<ProgramReader>) -> Seen<ProgramReader> {
    record
}

// What a page draws, through its form or its infolist.
fn draw(record: Seen<PageReader>) -> Seen<PageReader> {
    record
}

async fn program<U>(reads: &dyn ResourceReads<U>, user: &U) -> laravel::Result<Seen<ProgramReader>> {
    let record = reads.view_record(Some(user), "1", &[]).await?;
    Ok(answer(record))
}

fn page(record: Seen<ProgramReader>) -> Seen<PageReader> {
    draw(record)
}

fn main() {}
