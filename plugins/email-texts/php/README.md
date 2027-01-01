# Halogen Email Texts for Laravel PHP

Let your team word the emails that your application sends, in each language, from your [Halogen](https://halogenhq.dev) panel.

## Install

You need Halogen at the same version.

```shell
composer require halogen/email-texts
php artisan migrate
```

The migration creates the `halogen_email_texts` table.

Say who reads the texts and who changes them, in a service provider:

```php
use Illuminate\Support\Facades\Gate;

public function boot(): void
{
    Gate::define('viewEmailTexts', fn (User $user): bool => $user->isStaff());
    Gate::define('manageEmailTexts', fn (User $user): bool => $user->isAdmin());
}
```

Nobody sees the pages until you define them. Define `sendTestEmails` too if others than those who change a text may send a test.

## Declare an email

Let the mailable say what its text may hold. A tag is a value that only your code knows, and a text holds it by its name, as `{{ customer_name }}`:

```php
use Halogen\EmailTexts\DefaultText;
use Halogen\EmailTexts\EmailText;
use Halogen\EmailTexts\HasEmailText;
use Halogen\EmailTexts\InteractsWithEmailText;

final class OrderShipped extends Mailable implements HasEmailText
{
    use InteractsWithEmailText, Queueable, SerializesModels;

    public function __construct(public Order $order) {}

    public static function emailText(EmailText $text): EmailText
    {
        return $text->name('order-shipped')
            ->label(__('Order shipped'))
            ->description(__('It goes out as the parcel leaves.'))
            ->tags([
                'customer_name' => __('Customer name'),
                'order_number' => __('Order number'),
                'track_button' => __('Track button'),
            ])
            ->htmlTags('track_button')
            ->requiredTags('track_button')
            ->defaultUsing(fn (): DefaultText => new DefaultText(
                __('Your order {{ order_number }} is on its way'),
                __('<p>Hi {{ customer_name }},</p><p>{{ track_button }}</p>'),
            ));
    }

    public function emailTagValue(string $tag): string|Htmlable|null
    {
        return match ($tag) {
            'customer_name' => $this->order->customer_name,
            'order_number' => $this->order->number,
            'track_button' => EmailText::button(__('Track your order'), $this->order->tracking_url),
            default => null,
        };
    }

    public static function sample(): static
    {
        return new self(Order::factory()->make());
    }
}
```

| Setter | What it says |
|---|---|
| `name($name)` | The email's name in the table and in the address of its page |
| `label($label)`, `description($text)` | What the team calls the email, and when it goes out |
| `tags($labels)` | The tags that a text may use, with their labels |
| `requiredTags(...$names)` | The tags that a text must keep |
| `htmlTags(...$names)` | The tags whose value is HTML, such as a button. Only the body takes them |
| `view($name)` | The view around the body, which shows it with `{{ $body }}`. Laravel's mail layout, unless you name one of yours |
| `defaultUsing($text)` | The text that goes out until the team writes one |

`emailTagValue()` says what a tag reads in this email. The body escapes a string, and takes an `Htmlable` as it is. `sample()` gives an email with made-up values, for the preview and the test. Use no customer's data.

The default text is in the language of the email, so `__()` translates it. Its body is HTML. `emailTagValue()` and `sample()` run in the same language.

`InteractsWithEmailText` gives the mailable its `envelope()` and its `content()`. Write `attachments()` and `headers()` as in any mailable, and call `$this->replyTo()` or `$this->tag()` in the constructor.

Give the email a page, in `app/Admin/OrderShippedTextResource.php`:

```php
use Halogen\EmailTexts\EmailTextResource;

final class OrderShippedTextResource extends EmailTextResource
{
    protected string $email = OrderShipped::class;
}
```

Add the plugin and the page to the panel, in its provider:

```php
use Halogen\EmailTexts\EmailTexts;

return Panel::make('admin')
    ->resources([OrderShippedTextResource::class])
    ->plugins([
        EmailTexts::make()->locale('en', 'English')->locale('vi', 'Tiếng Việt'),
    ]);
```

## Send it

Send the mailable as you send any other, in the reader's language:

```php
Mail::to($order->email)->locale($order->locale)->queue(new OrderShipped($order));
```

A notification returns it from `toMail()`, with its recipient.

The mailable reads the texts from the cache as Laravel sends it, at most once in a request or a job. The worker builds a queued email, so a text that changes before then goes out in it.

## Which text goes out

The first of these that there is:

1. The team's text in the reader's language, or in that language without its region: `pt` for `pt-BR`.
2. Your code's default, if it has the reader's language.
3. The team's text in the application's fallback language.
4. Your code's default in the fallback language.

A text that names a tag that you removed, or that lacks one that you require, isn't sent. The next one is, the error is in the log, and the email's page says what is wrong.

## The pages

Each email has a page in **Email texts**, with a row for each language:

| Text | What goes out |
|---|---|
| Default | The next text in the order above, which the row shows |
| Changed | The team's text |
| Needs attention | The next text too, because the team's has a tag that is gone or lacks one that the email needs |

Open a language to change its subject and body. Type `{{` or use the menu to add a tag. The preview under the form follows what you type, and **Default text** shows what goes out without a text of this language.

| Action | What it does |
|---|---|
| Send a test | Sends the text that goes out, with the sample's values and `[Test]` before the subject, at most ten times a minute. Unsaved changes aren't in it. If it fails, the application's log says why |
| Reset to default | Removes the team's text in this language |

If two people save at the same time, the second save doesn't overwrite the first.

A mailable that adds a recipient of its own sends the test there too.

## Options

| Setter | What it does |
|---|---|
| `locale($tag, $name)` | Adds a language. Without any, the texts are in the panel's `contentLocale()`s, or in the languages that it speaks |
| `tenantTexts()` | Gives each tenant texts of its own |
| `navigationGroup('Website')` | Puts the pages in this sidebar group, in place of their own cluster |
| `cluster($class)` | Puts them in your cluster |

## Tenants

With `tenantTexts()`, each tenant words its own emails. A tenant without a text sends the application's, then your code's. Name the tenant in the mailable:

```php
public function emailTextTenant(): Shop
{
    return $this->order->shop;
}
```

In a panel with tenants and without `tenantTexts()`, the texts are the whole application's. Let only your own staff change them.

## Roles

If you give abilities to roles with [Halogen Permissions](https://halogenhq.dev/plugins/permissions), these are the plugin's. The gate still has to allow the user too.

| Ability | Allows | Your gate's ability |
|---|---|---|
| `EmailTextsPolicy::view_any`, `EmailTextsPolicy::view` | Reading the texts | `viewEmailTexts` |
| `EmailTextsPolicy::update` | Changing a text and resetting it | `manageEmailTexts` |
| `EmailTextsPolicy::send_test` | Sending a test to any address | `sendTestEmails`, or `manageEmailTexts` if you don't define it |

If your panel has an [activity log](https://halogenhq.dev/php/docs/0.x/resources/activity-log), it records who changed which text.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/docs/localization#using-translation-strings-as-keys):

```json
{
    "Email texts": "Textos de correo"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- A body holds text, links, headings, lists and quotes, and no images. Put your logo in the mail layout.
- The preview loads only the images that the panel's content security policy allows.
- Your code decides which emails there are and when they go out.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE)
