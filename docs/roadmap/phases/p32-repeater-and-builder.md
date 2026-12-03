# P32: Repeater and Builder

- **Status:** todo
- **Effort:** 6 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3
- **Depends on:** R4, P27; T32.2 also depends on P22 and S5
- **Priority:** must-v1 (Repeater on a JSON column); should-v1 (has-many Repeater, Builder)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T32.1 | A struct-columns macro `halogen::columns!(Member)` for serde structs, so `Form<Member>` binds typed fields. `Repeater::new(Post::members).schema(\|item: Form<Member>\| ..)` on `Json<Vec<Member>>` with per-item validation on nested paths (`LR/docs/validation.md:1474-1560`), `min_items`/`max_items`, and `max_items_for_processing(500)` by default, returning 413 before deserializing (6.x: `F6/docs/14-upgrade-guide.md:155`). Add, delete, reorder, collapse and clone. | `crates/halogen/src/form/fields/repeater.rs`, `crates/halogen-macros/src/columns.rs`, `packages/react/src/components/fields/repeater.tsx` | todo |
| T32.2 | `Repeater::has_many(Post::comments)` with `Form<Comment>`, relation-typed (D21); if S5 fails, the form is `Repeater::has_many(Comment::post_id)`. Children are written in the P22 transaction, each against its own policy, with an optional `order_column`. Document when to choose a relation manager instead. | `crates/halogen/src/form/fields/repeater_relationship.rs`, `crates/halogen-macros/src/resource.rs` | todo |
| T32.3 | `Builder::new(Page::content).block("heading", \|b: Form<HeadingBlock>\| ..)` over `#[serde(tag = "type", content = "data")]` enums, sharing the repeater runtime. | `crates/halogen/src/form/fields/builder.rs`, `packages/react/src/components/fields/builder.tsx` | todo |

**Acceptance:** 501 items return 413; a per-item error highlights the right item; has-many children roll back together.

## T32.1 design notes

- **Items derive `halogen::Input`, not a `columns!` macro.** The `Input` derive already gives a struct typed `InputField` constants that form fields bind to, and decodes it with the fields' normalizers. It now also implements `FormValue` for the struct, so `Json<Vec<Member>>` writes through the resource macro like any other column. A second macro would generate the same constants, so `columns!` would only add a name for the same thing.
- **`schema` takes a closure** (`.schema(|item: Form<Member>| item.components(..))`). The closure starts from a one-column `Form<Member>`, so the item type is inferred from the column and an item field of the parent model fails to compile. `Repeater::new` takes a `Json<Vec<T>>` or `Option<Json<Vec<T>>>` column (`ItemList`), and any other column fails with "a repeater can't write a column of type …".
- **Each item is validated on its own** with its form's rules and conditions, and its errors are keyed by path (`speakers.1.name`). An item that isn't an object fails as `speakers.1`, and the list's own rules (`min_items`, `max_items`, `list`) fail as `speakers`. Laravel for Rust's `Rules::each` takes a static `Validate` type, and an item form is built at runtime, so it can't be used.
- **`max_items_for_processing` defaults to 500** (`MAX_ITEMS_FOR_PROCESSING`), and `without_max_items_for_processing()` lifts it. A longer list is refused with a 413 before any item is resolved or decoded, on writes, Precognition requests and the edit page. A Precognition request and the edit page get the raw 413. A save gets what every client error on a write gets (`respond`): a danger toast, and a redirect back to the form.
- **The renderer** gives each item a store narrowed to the item: its values, its conditions evaluated over the item, and the errors under its path. Item controls get path ids (`speakers.0.name`), so a server error describes the right control, marks its item invalid, and expands it when it is collapsed. Items move with up and down buttons, not drag and drop. Adding and cloning stop at `max_items`, as Filament's do, and deleting is always allowed, because the list's validation reports a list that is too short.
- **Unsupported in items** (each panics at boot, naming the field): `unique`, file uploads, relationship and `options_from` selects, and field policies. These need a record or a request of their own per item. A disabled item field submits nothing, so its stored value is dropped on edit.

## T32.3 design notes

- **Blocks are typed keys, not strings.** `#[derive(halogen::Blocks)]` on the `#[serde(tag = "type", content = "data")]` enum gives each variant a `Block<E, B>` constant (`ContentBlock::heading` for `Heading(HeadingBlock)`), so the call is `Builder::new(Page::content).block(ContentBlock::heading, |block| ..)` rather than `block("heading", |b: Form<HeadingBlock>| ..)`. The key carries both the enum and the variant's struct: a block of another enum, or a field of another block's struct, fails to compile, and the closure's type is inferred. A string name can't tie the tag to the struct, so a mismatch would only surface as a failed decode on save. The enum needs `FormValue` for the resource macro's write path anyway, which the same derive implements.
- **The derive reads serde's own attributes** for the tag: `rename_all` (serde's rules) and a variant's `rename`. It refuses an enum without `tag = "type", content = "data"`, and a variant that doesn't hold exactly one struct, at compile time. A block's label is the variant's `#[label("..")]`, or its name in sentence case, as `HasLabel` does.
- **A block decodes through its struct's `FormValue`**, which the `Input` derive implements, so its values are normalized as a repeater item's are (a numeric `"45"` decodes as `45`).
- **It shares the repeater runtime.** The builder gives its field the repeater's `Items`, with an item form that dispatches on `type` to the block's form. The 413 count check, the per-item resolve and validation, and the edit page's formatting are the repeater's. Errors are keyed `content.0.data.title`. A block of an undeclared type, or whose `data` isn't an object, fails as `content.0` with the repeater's "Item 1 of the … field is invalid." The item-form checks (`unique`, uploads, relationships, `options_from`, policies) are shared too, and declaring a block twice panics at boot.
- **The renderer** reuses the repeater's item card, buttons, keys and narrowed item store, over the block's `data`. With several types, "Add to …" opens a menu of their labels, and with one it adds that block. A stored block of an undeclared type shows its type and no fields, so it can be deleted.
