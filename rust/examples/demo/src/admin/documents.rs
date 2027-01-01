//! The magazine's side of the Documents plugin (`halogen-documents`): a freelance writer's fee statement of a month, which
//! an admin opens beside the writer's invoice, keeps and sends to the writer.

use halogen_documents::{Document, DocumentDefinition, Documents, DocumentsUser};
use laravel::auth::Access;
use laravel::lang;
use laravel::mail::Message;
use laravel::time::tz::TimeZone;
use laravel::time::{ToSpan, civil};
use serde_json::{Value, json};

use crate::admin::actions::fee_access;
use crate::admin::navigation::Desk;
use crate::models::{Post, User};

/// The newsroom's zone, by which a post belongs to a month, wherever the admin reads the panel.
const ZONE: &str = "Asia/Ho_Chi_Minh";

/// The admins, who see what the magazine pays.
impl DocumentsUser for User {
    fn can_view_documents(&self) -> bool {
        self.is_admin()
    }

    fn can_manage_documents(&self) -> bool {
        self.is_admin()
    }
}

pub fn documents() -> Documents {
    Documents::default()
        .document::<FeeStatement>()
        .navigation_group(Desk::Administration)
}

/// What the magazine owes a writer for the posts that came out in a month, in the writer's language. Accounts pays by the
/// one that was sent, so a fee that an editor corrects later needs another version.
pub struct FeeStatement;

impl Document for FeeStatement {
    const ID: &'static str = "fee-statement";
    type Model = User;
    type User = User;

    fn definition(document: DocumentDefinition<User>) -> DocumentDefinition<User> {
        document
            .label("Monthly fee statement")
            .plural_label("Monthly fee statements")
            .email_label("Email fee statement")
            .remake_label("Make fee statement again")
            .view("documents.fee-statement")
            .file_name_with(|writer, month| {
                lang::get!(
                    ":name fee statement :month",
                    name = writer.name,
                    month = month_name(month)
                )
            })
            .locale_with(|writer| Some(writer.locale.clone()))
            .keys_with("Month", months)
            .kept()
            .recipient_with(|writer| Some(writer.email.clone()))
            .mail_with(|writer, statement| {
                Ok(Message::new()
                    .subject(lang::get!("Your fee statement"))
                    .text(lang::get!(
                        "Hi :name,\n\nYour fee statement is attached.",
                        name = writer.name
                    ))
                    .attach(statement))
            })
    }

    async fn authorize(user: &User, _writer: &User) -> laravel::Result<Access> {
        Ok(fee_access(user))
    }

    async fn data(writer: &User, month: &str) -> laravel::Result<Value> {
        let zone = TimeZone::get(ZONE)?;
        let first: civil::Date = format!("{month}-01").parse()?;
        let next = first.checked_add(1.month())?;
        let posts = Post::query()
            .filter(Post::user_id.eq(writer.id))
            .filter(Post::fee.is_not_null())
            .filter(Post::published.eq(true))
            .filter(Post::published_at.ge(first.to_zoned_datetime(zone.clone())?.timestamp()))
            .filter(Post::published_at.lt(next.to_zoned_datetime(zone.clone())?.timestamp()))
            .order_by(Post::published_at.asc())
            .order_by(Post::id.asc())
            .get()
            .await?;
        let total: i64 = posts.iter().filter_map(|post| post.fee).sum();
        let rows: Vec<Value> = posts
            .iter()
            .map(|post| {
                let published = post
                    .published_at
                    .map(|at| at.to_zoned_datetime(zone.clone()).date().to_string());
                json!({ "title": post.title, "published": published, "fee": spaced(post.fee.unwrap_or_default()) })
            })
            .collect();
        Ok(json!({
            "locale": writer.locale,
            "writer": writer.name,
            "email": writer.email,
            "month": month_name(month),
            "posts": rows,
            "total": spaced(total),
        }))
    }
}

/// The last 12 months that have ended, the newest first: a statement is kept, and posts still come out in the month under
/// way.
fn months() -> Vec<(String, String)> {
    let Ok(zone) = TimeZone::get(ZONE) else {
        return Vec::new();
    };
    let first = laravel::now().with_time_zone(zone).date().first_of_month();
    (1..=12_i64)
        .filter_map(|ago| first.checked_sub(ago.months()).ok())
        .map(|month| {
            let key = month.strftime("%Y-%m").to_string();
            let name = month_name(&key);
            (key, name)
        })
        .collect()
}

/// `2026-12` as `12/2026`, which reads alike in English and in Vietnamese.
fn month_name(key: &str) -> String {
    key.split_once('-')
        .map_or_else(|| key.to_owned(), |(year, month)| format!("{month}/{year}"))
}

/// `1500000` as `1 500 000`, which reads alike in English and in Vietnamese.
fn spaced(amount: i64) -> String {
    let digits = amount.to_string();
    let mut spaced = String::with_capacity(digits.len() * 2);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            spaced.push('\u{a0}');
        }
        spaced.push(digit);
    }
    spaced
}
