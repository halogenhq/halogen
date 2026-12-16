use std::any::TypeId;
use std::cell::RefCell;

use laravel::auth::Access;

use super::RecordAbility;

tokio::task_local! {
    static READING: Reading;
}

// The record and the user are known by their addresses, which hold while `reading` borrows both.
struct Reading {
    user: Option<usize>,
    record: usize,
    decisions: RefCell<Vec<Decision>>,
}

struct Decision {
    resource: TypeId,
    ability: RecordAbility,
    access: Access,
}

/// Runs `read`, which reads `record` for `user`, so that the policy says once what it says of each ability on
/// that record: what the user may do to it, its actions' states and the bulk actions that take it read the
/// same answers (see [`decided`]). The answers end with `read`, so a write that follows asks again.
pub async fn reading<U, M, T>(user: Option<&U>, record: &M, read: impl Future<Output = T>) -> T {
    let reading = Reading {
        user: user.map(address),
        record: address(record),
        decisions: RefCell::default(),
    };
    READING.scope(reading, read).await
}

/// What the policy of the resource `R` says of `ability` on `record` for `user`, or a guest when `user` is
/// `None`: what it said already while [`reading`] that record for that user, or else what `ask` gives. An
/// error isn't kept.
///
/// # Errors
///
/// As `ask` fails.
pub async fn decided<R: 'static, U, M>(
    user: Option<&U>,
    record: &M,
    ability: RecordAbility,
    ask: impl Future<Output = laravel::Result<Access>>,
) -> laravel::Result<Access> {
    let (resource, user, record) = (TypeId::of::<R>(), user.map(address), address(record));
    if let Some(access) = kept(resource, user, record, ability) {
        return Ok(access);
    }
    let access = ask.await?;
    keep(resource, user, record, ability, &access);
    Ok(access)
}

fn address<T>(value: &T) -> usize {
    std::ptr::from_ref(value).addr()
}

fn kept(resource: TypeId, user: Option<usize>, record: usize, ability: RecordAbility) -> Option<Access> {
    let find = |reading: &Reading| {
        let decisions = reading.decisions.borrow();
        let decision = decisions
            .iter()
            .find(|decision| decision.resource == resource && decision.ability == ability)?;
        (reading.user == user && reading.record == record).then(|| decision.access.clone())
    };
    READING.try_with(find).ok().flatten()
}

fn keep(resource: TypeId, user: Option<usize>, record: usize, ability: RecordAbility, access: &Access) {
    // Outside a reading, nothing keeps an answer.
    let _ = READING.try_with(|reading| {
        if reading.user == user && reading.record == record {
            reading.decisions.borrow_mut().push(Decision {
                resource,
                ability,
                access: access.clone(),
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    struct Posts;
    struct Drafts;

    struct Post {
        is_locked: bool,
    }

    struct Desk {
        asked: AtomicUsize,
    }

    impl Desk {
        async fn decide<R: 'static>(&self, user: Option<&&str>, post: &Post, ability: RecordAbility) -> bool {
            let ask = async {
                self.asked.fetch_add(1, Ordering::Relaxed);
                Ok(Access::from(!post.is_locked))
            };
            decided::<R, _, _>(user, post, ability, ask).await.unwrap().allowed()
        }

        fn asked(&self) -> usize {
            self.asked.swap(0, Ordering::Relaxed)
        }
    }

    #[tokio::test]
    async fn the_policy_answers_once_about_each_ability_on_the_record_being_read() {
        let desk = Desk {
            asked: AtomicUsize::new(0),
        };
        let (open, locked) = (Post { is_locked: false }, Post { is_locked: true });
        let (ann, bao) = ("Ann", "Bao");
        reading(Some(&ann), &open, async {
            for _ in 0..3 {
                assert!(desk.decide::<Posts>(Some(&ann), &open, RecordAbility::Update).await);
            }
            assert_eq!(desk.asked(), 1);

            assert!(desk.decide::<Posts>(Some(&ann), &open, RecordAbility::Delete).await);
            assert!(desk.decide::<Drafts>(Some(&ann), &open, RecordAbility::Update).await);
            assert_eq!(desk.asked(), 2, "another ability, and another resource's policy");

            for _ in 0..2 {
                assert!(!desk.decide::<Posts>(Some(&ann), &locked, RecordAbility::Update).await);
                assert!(desk.decide::<Posts>(Some(&bao), &open, RecordAbility::Update).await);
                assert!(desk.decide::<Posts>(None, &open, RecordAbility::Update).await);
            }
            assert_eq!(desk.asked(), 6, "another record, another user and a guest");
        })
        .await;

        for _ in 0..2 {
            assert!(desk.decide::<Posts>(Some(&ann), &open, RecordAbility::Update).await);
        }
        assert_eq!(desk.asked(), 2, "nothing is kept past the reading");
    }

    #[tokio::test]
    async fn a_failed_check_is_asked_again() {
        let post = Post { is_locked: false };
        reading(None::<&&str>, &post, async {
            let fails = async { Err(laravel::abort(500)) };
            let failed = decided::<Posts, _, _>(None::<&&str>, &post, RecordAbility::View, fails).await;
            assert!(failed.is_err());
            let answers = async { Ok(Access::allow()) };
            let decided = decided::<Posts, _, _>(None::<&&str>, &post, RecordAbility::View, answers).await;
            assert!(decided.unwrap().allowed());
        })
        .await;
    }
}
