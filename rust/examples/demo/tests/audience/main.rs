//! The audience desk: the newsletter's subscribers and its issues, and the readers' data that no AI
//! client reaches.

#[path = "../support/mod.rs"]
mod support;

use laravel::broadcast::{BroadcastFake, Broadcasted};

mod api;
mod deliveries;
mod export;
mod import;
mod issues;
mod lead_issues;
mod lead_option_forms;
mod lead_picks;
mod mcp;
mod subscribers;

/// How many records each `RecordsChanged` of `broadcasts` names, each on its resource's channel and on a channel of each
/// record.
fn records_told(broadcasts: &BroadcastFake) -> Vec<usize> {
    let told = |sent: &Broadcasted| {
        let keys = sent.payload["keys"].as_array().map_or(0, Vec::len);
        assert_eq!(sent.channels.len(), 1 + keys, "{:?}", sent.payload);
        keys
    };
    broadcasts.broadcast_named("RecordsChanged").iter().map(told).collect()
}
