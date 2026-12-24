//! A write of a large form fits the stack of a server's thread, which is 2 MiB.

use std::env;
use std::process::Command;

// Below a server's 2 MiB, for what a host's own handlers add.
const KIB: usize = 1792;

#[test]
fn a_meetups_writes_fit_a_servers_thread() {
    for test in [
        "agenda::a_create_writes_the_items_in_order_and_the_edit_page_shows_them",
        "agenda::an_update_keeps_creates_changes_reorders_and_deletes_the_records",
        "agenda::a_meetup_goes_only_with_a_programme_its_deleter_may_remove",
    ] {
        // An overflow ends the process, so each write has its own. With one test thread, the test would run on the
        // main thread, which has another stack.
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", test, "--test-threads=2"])
            .env("RUST_MIN_STACK", (KIB * 1024).to_string())
            .output()
            .unwrap();
        let printed = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && printed.contains("1 passed"),
            "{test} needs more than {KIB} KiB or fails: {printed}{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
