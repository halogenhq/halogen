//! `halogen:install`'s offer to star Halogen's repository through the GitHub CLI.

use std::fs;
use std::path::{Path, PathBuf};

use laravel::console::Console;
use laravel::process::Process;
use laravel::time::ToSpan;

const REPOSITORY: &str = "halogenhq/halogen";

/// Asks to star Halogen's repository when `gh` is signed in and the user hasn't starred it or
/// declined before. Nothing here fails the installation.
pub(super) async fn offer(console: &mut Console) {
    if let Some(declined) = declined_path()
        && should_ask(&declined).await
    {
        ask(console, &declined).await;
    }
}

async fn ask(console: &mut Console, declined: &Path) {
    match console
        .confirm(format!("Would you like to star {REPOSITORY} on GitHub?"))
        .default(false)
        .await
    {
        Ok(true) if star().await => console.success(format!("Starred `{REPOSITORY}`. Thank you!")),
        Ok(true) => console.warn(format!("Couldn't star `{REPOSITORY}`.")),
        Ok(false) => decline(declined),
        Err(_) => {}
    }
}

fn declined_path() -> Option<PathBuf> {
    Some(std::env::home_dir()?.join(".halogen/declined-stars"))
}

async fn should_ask(declined: &Path) -> bool {
    let declined = fs::read_to_string(declined).unwrap_or_default();
    !declined.lines().any(|line| line == REPOSITORY)
        && gh(&["auth", "status"]).await
        && !gh(&["api", &format!("user/starred/{REPOSITORY}")]).await
}

async fn star() -> bool {
    gh(&["api", "--method", "PUT", &format!("user/starred/{REPOSITORY}")]).await
}

fn decline(declined: &Path) {
    let mut lines = fs::read_to_string(declined).unwrap_or_default();
    lines.push_str(REPOSITORY);
    lines.push('\n');
    if let Some(directory) = declined.parent() {
        let _ = fs::create_dir_all(directory);
    }
    let _ = fs::write(declined, lines);
}

/// Whether `gh` with `arguments` succeeds within five seconds.
async fn gh(arguments: &[&str]) -> bool {
    Process::new(std::iter::once("gh").chain(arguments.iter().copied()))
        .timeout(5.seconds())
        .env("GH_PROMPT_DISABLED", "1")
        .run()
        .await
        .is_ok_and(|result| result.successful())
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::LazyLock;

    use laravel::console::command;
    use laravel::testing::MakesConsoleRequests;
    use laravel::{Application, process};

    use super::*;

    fn application() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    struct Home(PathBuf);

    impl Home {
        fn new(name: &str) -> Self {
            let home = std::env::temp_dir().join(format!("halogen-star-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&home);
            Self(home)
        }

        fn declined(&self) -> PathBuf {
            self.0.join(".halogen/declined-stars")
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const NOT_STARRED: &str = "gh api user/starred/halogenhq/halogen";

    #[laravel::test]
    async fn asks_a_signed_in_user_who_hasnt_starred_the_repository() {
        application()
            .scope(async || {
                let home = Home::new("asks");
                let processes = process::fake()
                    .with("gh auth status", "")
                    .with(NOT_STARRED, process::result().exit_code(1))
                    .prevent_stray_processes();

                assert!(should_ask(&home.declined()).await);
                processes
                    .assert_ran_in_order(["gh auth status", NOT_STARRED])
                    .assert_ran_where(|process| {
                        process.timeout() == Some(5.seconds().into())
                            && process.env("GH_PROMPT_DISABLED") == Some("1".as_ref())
                    });
            })
            .await;
    }

    #[laravel::test]
    async fn skips_a_repository_already_starred() {
        application()
            .scope(async || {
                let home = Home::new("starred");
                let _processes = process::fake();

                assert!(!should_ask(&home.declined()).await);
            })
            .await;
    }

    #[laravel::test]
    async fn skips_when_gh_is_missing_signed_out_or_slow() {
        application()
            .scope(async || {
                let home = Home::new("gh");
                for result in [
                    process::result().failed_to_start(io::ErrorKind::NotFound),
                    process::result().exit_code(1),
                    process::result().timed_out(),
                ] {
                    let processes = process::fake().with("gh auth status", result);

                    assert!(!should_ask(&home.declined()).await);
                    processes.assert_not_ran(NOT_STARRED);
                }
            })
            .await;
    }

    #[laravel::test]
    async fn a_declined_repository_is_not_asked_again() {
        application()
            .scope(async || {
                let home = Home::new("declined");
                let processes = process::fake();
                fs::create_dir_all(home.declined().parent().unwrap()).unwrap();
                fs::write(home.declined(), "laravel/rust\n").unwrap();

                decline(&home.declined());

                assert_eq!(
                    fs::read_to_string(home.declined()).unwrap(),
                    "laravel/rust\nhalogenhq/halogen\n"
                );
                assert!(!should_ask(&home.declined()).await);
                processes.assert_nothing_ran();
            })
            .await;
    }

    static ASKED: LazyLock<Home> = LazyLock::new(|| Home::new("default"));

    #[command("star")]
    async fn ask_command(console: &mut Console) {
        ask(console, &ASKED.declined()).await;
    }

    #[laravel::test]
    async fn the_default_answer_declines() {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_commands(|commands, _| {
                commands.add::<ask_command>();
            })
            .create();

        app.scope(async || {
            let processes = process::fake();

            app.command("star -n").await.assert_successful();

            let declined = fs::read_to_string(ASKED.declined());
            let _ = fs::remove_dir_all(&ASKED.0);
            processes.assert_nothing_ran();
            assert_eq!(declined.unwrap(), "halogenhq/halogen\n");
        })
        .await;
    }

    #[laravel::test]
    async fn declining_creates_the_file() {
        let home = Home::new("creates");

        decline(&home.declined());

        assert_eq!(fs::read_to_string(home.declined()).unwrap(), "halogenhq/halogen\n");
    }

    #[laravel::test]
    async fn starring_puts_the_repository_through_gh() {
        application()
            .scope(async || {
                let processes = process::fake();

                assert!(star().await);
                processes.assert_ran("gh api --method PUT user/starred/halogenhq/halogen");

                let _failing = process::fake().with("gh *", process::result().exit_code(1));
                assert!(!star().await);
            })
            .await;
    }
}
