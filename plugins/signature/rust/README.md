# Halogen Signature for Laravel Rust

Take a signature on a record of your [Halogen](https://halogenhq.dev) panel: in a form, in an action, on a record's page, in a list and in a filter.

> [!IMPORTANT]
> A signature here records that somebody signed on a colleague's device, when, and which words they read. It doesn't prove who signed: the name is what was typed. Where the law or a contract asks for more, use a service made for it.

## Install

You need Halogen at the same version.

```shell
cargo add halogen-signature
```

Make a migration for the table of the signatures:

```rust
tx.schema()
    .create("halogen_signatures", |table| {
        table.id();
        table.morphs("record");
        table.string("name");
        table.string("signer");
        table.string("method");
        table.text("statement").nullable();
        table.string("disk");
        table.string("path");
        table.string("collected_by").nullable();
        table.timestamp("signed_at");

        table.unique(["record_type", "record_id", "name"]);
    })
    .await
```

`table.morphs("record")` is for records with integer keys. For UUIDs, write `table.uuid_morphs("record")`, and for ULIDs `table.ulid_morphs("record")`. The table takes one kind of key. SQLite stores the wrong kind without an error and PostgreSQL refuses it, so check this line against the keys of your models.

Add the plugin to the panel, in `src/admin/mod.rs`, with each model whose records are signed:

```rust
use halogen_signature::Signatures;

Panel::new(AdminPolicy::view_panel)
    .resource::<DeliveryResource>()
    .plugin_with(Signatures::new().disk("local").owner::<Delivery>())
```

`owner` deletes the signatures of a deleted record with it, and their pictures. A record in the trash keeps its signatures until it is gone for good. A query that deletes many records at once fires no events, so delete their signatures yourself.

## Sign a record

Name the signature once, then use it in the form, the table and the record page:

```rust
use halogen::ability;
use halogen_signature::Signature;

fn receipt() -> Signature<Delivery> {
    Signature::new("receipt")
        .label("Received by")
        .statement("I received the parcels in good order.")
        .clearable_for(ability!(DeliveryPolicy::clear_signature))
}

#[halogen::resource(model = Delivery, policy = DeliveryPolicy)]
impl halogen::ResourceHooks for DeliveryResource {
    fn form(form: Form<Delivery>) -> Form<Delivery> {
        form.components((TextInput::new(Delivery::title).required(), receipt().field()))
    }

    fn table(table: Table<Delivery>) -> Table<Delivery> {
        table
            .columns((TextColumn::new(Delivery::title), receipt().column()))
            .filters([receipt().filter::<User>()])
    }

    fn infolist(infolist: Infolist<Delivery>) -> Infolist<Delivery> {
        infolist.components([receipt().entry()])
    }
}
```

| Method | What you get |
|---|---|
| `field()` | A name and a box to sign in, in a form. It takes every setter of a field, such as `required()` |
| `input(column)` | The same, in an action's modal |
| `entry()` | Who signed, when and on what, with the picture. It reads the value of the form's field, so keep the field in the form |
| `column()` | The picture in a list |
| `filter::<User>()` | The signed records, or the others |

| Setter | What it does |
|---|---|
| `label(label)` | Names the signature, such as "Received by" |
| `statement(statement)` | What the signer agrees to, above the box. Each signature keeps the words that its signer read |
| `clearable_for(ability)` | Lets those clear a saved signature whom the ability allows over the record. Nobody may, unless set |

The signer types a name, signs in the box and accepts. The save of the form stores the signature. Somebody who can't draw uses the name as the signature, with the keyboard alone, and the record says that it was typed.

If you give the field a `visible_for`, give the entry and the column the same one. A filter has no such setter, and it tells who uses it which records are signed. Leave it out of a table whose readers may not know that.

A signature's `statement` and `label` are texts of your application, so its language files translate them.

### Clear a signature

Nobody changes a saved signature. Whoever the ability allows clears it, and may sign again in the same save:

```rust
impl DeliveryPolicy {
    pub fn clear_signature(user: &User, _delivery: &Delivery) -> bool {
        user.is_admin
    }
}
```

If you give abilities to roles with [Halogen Permissions](https://halogenhq.dev/plugins/permissions), this one is listed with your policy's others, under the name that `ability!` gives it. The role and the policy both have to allow the user.

To keep a signed record as it is, add a column such as `delivered_at`, set it when somebody signs, and refuse the edit in your policy's `update`.

### Sign in an action

A driver may sign for a delivery without editing it. Give the input of the action the name of the signature:

```rust
use halogen_signature::SignatureValue;

/// Hands a delivery over to whoever signs for it.
#[derive(Action)]
pub struct HandOver;

#[derive(Input, Serialize, Deserialize)]
pub struct HandOverInput {
    pub receipt: SignatureValue,
}

impl Action for HandOver {
    type Model = Delivery;
    type User = User;
    type Input = HandOverInput;

    fn definition(definition: ActionDefinition<Delivery, HandOverInput>) -> ActionDefinition<Delivery, HandOverInput> {
        definition.schema([receipt().input(HandOverInput::receipt).required()])
    }

    async fn authorize(user: &User, _delivery: &Delivery) -> laravel::Result<Access> {
        Ok(user.is_driver.into())
    }

    async fn handle(delivery: &mut Delivery, _user: &User, input: HandOverInput) -> laravel::Result<ActionResult> {
        receipt().sign(delivery, input.receipt).await?;
        Ok(ActionResult::success("Handed over."))
    }
}
```

The action's own check says who may sign. A record that is signed already gets a validation error.

## Use a signature in your code

| Method | What it does |
|---|---|
| `find(&record)` | The signature, or `None`: `id`, `name`, `signer`, `method`, `statement`, `collected_by`, `signed_at` and `picture()` |
| `is_signed(&record)` | Whether somebody signed |
| `sign(&record, value)` | Signs the record with what an action's input holds |
| `clear(&record)` | Deletes the signature and its picture, whoever asks. Check who may first |

`picture()` is a PNG of dark ink on white. Put it in a PDF, or attach it to an email:

```rust
if let Some(signed) = receipt().find(&delivery).await? {
    let message = message.attach(Attachment::from_bytes(signed.picture().await?, "signature.png"));
}
```

## Where the pictures are

The pictures are in the directory `signatures` of your application's default disk. `disk` and `directory` change that. If several panels add the plugin, give it the same disk in each.

The disk is private and signs URLs. The application doesn't start with a disk that anybody reads, or one that signs no URLs. If it's a bucket, such as one on S3, keep the bucket itself private: its policy decides who reads the files, and the plugin can't see it. The panel lets the browser load the pictures from the bucket's address. A local disk signs URLs once it has a `mount`. A page links to a picture for 30 minutes.

## Personal data

`halogen_signatures` holds the name of the signer, the time, the words that they agreed to, and in `collected_by` the ID of the user who was signed in on the device, or of the one who [acted as them](https://halogenhq.dev/rust/docs/0.x/users/impersonation). The disk holds the picture. Both stay until the record is deleted or somebody clears the signature. How fast and how hard somebody drew never leaves the browser.

If you keep an [activity log](https://halogenhq.dev/rust/docs/0.x/resources/activity-log), it stores the signer's name when somebody signs or clears, and never the picture.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/rust/docs/0.x/localization):

```json
{
    "Sign here": "Firme aquí"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- A record holds one signature of each name. For two people, name two signatures.
- The API, the MCP server and the assistant read who signed, when and on what. They never sign or clear.
- A copy of a record is unsigned. An import and an export leave signatures out.
- Nobody signs offline, or from a link in an email.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE). The box is drawn with [Signature Pad](https://github.com/szimek/signature_pad), whose MIT license is in [`dist/licenses.md`](dist/licenses.md).
