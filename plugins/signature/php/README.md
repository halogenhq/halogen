# Halogen Signature for Laravel PHP

Take a signature on a record of your [Halogen](https://halogenhq.dev) panel: in a form, in an action, on a record's page, in a list and in a filter.

> [!IMPORTANT]
> A signature here records that somebody signed on a colleague's device, when, and which words they read. It doesn't prove who signed: the name is what was typed. Where the law or a contract asks for more, use a service made for it.

## Install

You need Halogen at the same version.

```shell
composer require halogen/signature
```

Make a migration for the table of the signatures:

```php
Schema::create('halogen_signatures', function (Blueprint $table): void {
    $table->id();
    $table->morphs('record');
    $table->string('name');
    $table->string('signer');
    $table->string('method');
    $table->text('statement')->nullable();
    $table->string('disk');
    $table->string('path');
    $table->string('collected_by')->nullable();
    $table->timestamp('signed_at');

    $table->unique(['record_type', 'record_id', 'name']);
});
```

`$table->morphs('record')` is for records with integer keys. For UUIDs, write `$table->uuidMorphs('record')`, and for ULIDs `$table->ulidMorphs('record')`. The table takes one kind of key. SQLite stores the wrong kind without an error and PostgreSQL refuses it, so check this line against the keys of your models.

Add the plugin to the panel, in its provider, with each model whose records are signed:

```php
use Halogen\Signature\Signatures;

return Panel::make('admin')
    ->resources([DeliveryResource::class])
    ->plugins([Signatures::make()->disk('local')->owner(Delivery::class)]);
```

`owner` deletes the signatures of a deleted record with it, and their pictures. A record in the trash keeps its signatures until it is gone for good. A query that deletes many records at once fires no events, so delete their signatures yourself.

## Sign a record

Name the signature once, then use it in the form, the table and the record page:

```php
use Halogen\Signature\Signature;

private static function receipt(): Signature
{
    return Signature::make('receipt')
        ->label(__('Received by'))
        ->statement(__('I received the parcels in good order.'))
        ->clearableFor('clearSignature');
}

public function form(Columns $delivery): Form
{
    return Form::make([
        TextInput::make($delivery->title)->required(),
        self::receipt()->field($delivery->input('receipt')),
    ]);
}

public function table(Columns $delivery): Table
{
    return Table::make([TextColumn::make($delivery->title), self::receipt()->column()])
        ->filters([self::receipt()->filter()]);
}

public function infolist(Columns $delivery): Infolist
{
    return Infolist::make([self::receipt()->entry()]);
}
```

`input('receipt')` names a value that no column of the model holds. Give it the name of the signature.

| Method | What you get |
|---|---|
| `field($delivery->input('receipt'))` | A name and a box to sign in, in a form. It takes every setter of a field, such as `required()` |
| `input($input->receipt)` | The same, in an action's modal |
| `entry()` | Who signed, when and on what, with the picture |
| `column()` | The picture in a list |
| `filter()` | The signed records, or the others |

| Setter | What it does |
|---|---|
| `label($label)` | Names the signature, such as "Received by" |
| `statement($statement)` | What the signer agrees to, above the box. Each signature keeps the words that its signer read |
| `clearableFor($ability)` | Lets those clear a saved signature whom the ability allows over the record. Nobody may, unless set |

The signer types a name, signs in the box and accepts. The save of the form stores the signature. Somebody who can't draw uses the name as the signature, with the keyboard alone, and the record says that it was typed.

If you give the field a `visibleFor`, give the entry and the column the same one. A filter has no such setter, and it tells who uses it which records are signed. Leave it out of a table whose readers may not know that.

### Clear a signature

Nobody changes a saved signature. Whoever the ability allows clears it, and may sign again in the same save:

```php
public function clearSignature(User $user, Delivery $delivery): bool
{
    return $user->is_admin;
}
```

If you give abilities to roles with [Halogen Permissions](https://halogenhq.dev/plugins/permissions), this one is listed with your policy's others. The role and the policy both have to allow the user.

To keep a signed record as it is, add a column such as `delivered_at`, set it when somebody signs, and refuse the edit in your policy's `update`.

### Sign in an action

A driver may sign for a delivery without editing it. Give the input of the action the name of the signature:

```php
use Halogen\Signature\NewSignature;

final readonly class HandOverInput implements Input
{
    public function __construct(public NewSignature $receipt) {}
}

/** @extends Action<Delivery, HandOverInput> */
final class HandOver extends Action
{
    public function ability(): string
    {
        return 'handOver';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(HandOverInput::class, fn (Columns $input): array => [
            Receipt::signature()->input($input->receipt)->required(),
        ]);
    }

    public function handle(Delivery $delivery, HandOverInput $input): ActionResult
    {
        Receipt::signature()->sign($delivery, $input->receipt);

        return ActionResult::success(__('Handed over.'));
    }
}
```

Here the signature comes from a class of its own, `Receipt`, which the resource and the action share.

The action's own check says who may sign. A record that is signed already gets a validation error.

## Use a signature in your code

| Method | What it does |
|---|---|
| `find($record)` | The signature, or `null`: `id`, `name`, `signer`, `method`, `statement`, `collected_by`, `signed_at` and `picture()` |
| `isSigned($record)` | Whether somebody signed |
| `sign($record, $signature)` | Signs the record with what an action's input holds |
| `clear($record)` | Deletes the signature and its picture, whoever asks. Check who may first |

`picture()` is a PNG of dark ink on white. Put it in a PDF, or attach it to an email:

```php
public function attachments(): array
{
    $signed = Receipt::signature()->find($this->delivery);

    return $signed === null ? [] : [
        Attachment::fromData(fn (): string => $signed->picture(), 'signature.png')->withMime('image/png'),
    ];
}
```

## Where the pictures are

The pictures are in the directory `signatures` of your application's default disk. `disk` and `directory` change that. If several panels add the plugin, give it the same disk in each.

The disk is private and signs URLs. The application doesn't start with a disk that anybody reads, or one that signs no URLs. If it's a bucket, such as one on S3, keep the bucket itself private: its policy decides who reads the files, and the plugin can't see it. The panel lets the browser load the pictures from the bucket's address. A local disk signs URLs once it has `'serve' => true`. A page links to a picture for 30 minutes.

## Personal data

`halogen_signatures` holds the name of the signer, the time, the words that they agreed to, and in `collected_by` the ID of the user who was signed in on the device, or of the one who [acted as them](https://halogenhq.dev/php/docs/0.x/users/impersonation). The disk holds the picture. Both stay until the record is deleted or somebody clears the signature. How fast and how hard somebody drew never leaves the browser.

If you keep an [activity log](https://halogenhq.dev/php/docs/0.x/resources/activity-log), it stores the signer's name when somebody signs or clears, and never the picture.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/docs/localization#using-translation-strings-as-keys):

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
