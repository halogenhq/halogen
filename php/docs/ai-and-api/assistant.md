# Assistant

Add a side panel where your team asks about records in their own words and approves each change before it runs.

## Introduction

The assistant is a side panel where your team asks questions about their records in their own words. It looks up the records, and it proposes changes for the user to approve. You create it with `Assistant::make` and pass it to the panel's `assistant` method. This one belongs to a store:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Assistant\Assistant;

return $panel->assistant(
    Assistant::make()
        ->provider('anthropic')
        ->description('Ask about the orders, the customers and the catalog.')
        ->suggestions('Which orders wait to ship?', 'Which products run low?')
        ->instructions('An order ships once it is paid. A product runs low under ten units in stock.'),
);
```

Your team opens it from any page with a button in the panel or with `Cmd+J` (`Ctrl+J` on Windows and Linux). `Enter` sends a message and `Shift+Enter` starts another line. `Escape` moves the focus back to the page. On a small screen, where the assistant covers the page, `Escape` closes it.

The assistant reads only the resources you open to it, so an assistant without any can answer nothing about your records. Read [Choosing What AI Can Do](resource-access.md) to open the first ones. It works as the logged-in user, and can't see a record that the user can't see.

## Setting up the assistant

### Creating the tables

Your database keeps each user's conversations. The assistant talks to the model through [Laravel's AI SDK](https://laravel.com/docs/13.x/ai-sdk). Install it, then add the tables:

```sh
composer require laravel/ai
php artisan vendor:publish --tag=halogen-assistant-migrations
php artisan migrate
```

The panel finds the tables by itself. If you don't have a panel yet, `php artisan halogen:install --assistant` writes one with its assistant and the migration.

Titles and messages are encrypted in the database. Users see only their own conversations, and each panel and tenant keeps its conversations apart.

If a table is missing, `php artisan halogen:doctor` says so.

### Choosing a provider

The assistant needs a model from an AI provider. Name one of the providers in `config/ai.php` with the `provider` method, as the first example does, and put its key in your `.env` file:

```ini {title=".env"}
ANTHROPIC_API_KEY=your-key
```

The assistant works with these drivers:

| Driver | You must set | Default model |
|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY` | `gpt-6.2-sol` |
| `openai-compatible` | An address and a model in `config/ai.php` | None |

To use another model, pass its name as the second argument, as in `provider('anthropic', 'claude-haiku-5-5')`. For Ollama, add an `openai-compatible` provider with the address `http://localhost:11434/v1`. With less than 24 GB of video memory, Ollama gives a model a context of 4,000 tokens, and the assistant's instructions and tools fill more than half of it, so set `OLLAMA_CONTEXT_LENGTH` to `64000`, or to as much as your server can hold.

Until the provider has a key, the assistant doesn't appear in the panel. If you can't see why, run `php artisan halogen:doctor`, which names what is missing. If `config/ai.php` doesn't have the provider, or if the provider has another driver of Laravel's, such as `gemini`, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on.

To turn the assistant on in some environments only, pass a value from your configuration. With `null`, it is off.

## Choosing who may use it

By default, everyone who can open the panel can use the assistant. To limit it, pass the name of a [gate](https://laravel.com/docs/13.x/authorization#gates) to the `visibleFor` method. Here, only admins may use it:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Assistant\Assistant;

return Assistant::make()
    ->provider('anthropic')
    ->visibleFor('use-assistant');
```

```php title="app/Providers/AppServiceProvider.php"
use App\Models\User;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        // The admins ask the assistant, and the rest of the team works in the panel's pages.
        Gate::define('use-assistant', fn (User $user): bool => $user->isAdmin());
    }
}
```

Other users don't see the assistant, and its addresses answer them with a `404`. The same happens while an admin is [signed in as another user](../users/impersonation.md).

## Customizing the assistant

### Writing the first screen

An empty conversation tells the user what they may ask. Write a line of text with the `description` method and offer some questions with `suggestions`, as the first example does.

You may offer up to four questions. With more than four, `suggestions` throws an exception.

If the questions depend on the user, pass a function to the `suggestionsUsing` method instead. Only the first four it returns are shown:

```php title="app/Providers/AdminPanelProvider.php"
use App\Models\User;
use Halogen\Assistant\Assistant;

return Assistant::make()
    ->provider('anthropic')
    ->suggestionsUsing(fn (User $user): array => $user->isAdmin()
        ? ['How did sales go this week?', 'Which products run low?']
        : ['Which orders wait to ship?', 'What did we ship today?']);
```

### Explaining your business to the model

The model doesn't know what "running low" means in your store. To explain such things, use the `instructions` method, as the first example does. The model reads your text after Halogen's own instructions.

Instructions guide the model, but they don't protect your data. To keep the assistant away from a field or an action, use [resource access](resource-access.md).

### Changing the shortcut

To open the assistant with other keys, use the `keyBindings` method. Your keys replace `Cmd+J`:

```php title="app/Providers/AdminPanelProvider.php"
return Assistant::make()
    ->provider('anthropic')
    ->keyBindings('mod+i');
```

`mod` stands for `Cmd` on a Mac and `Ctrl` elsewhere.

### Letting it run an action of a page or the panel

You open the actions of a resource on the [resource](resource-access.md). For an action of a page or of the whole panel, use the assistant's `action` method, as shown under [actions outside a resource](resource-access.md#open-an-action-outside-a-resource).

## Working with the assistant

### Sharing what is on the page

Above the message, the user sees what goes along with it. The record, the list or the [saved screen](assistant-screens.md) they are looking at is included, and they may remove it. A selection or an unsaved form is shared only if the user turns it on. The pages of a resource that isn't [open to AI](resource-access.md) share nothing.

A message may share up to ten items. These limits apply:

- A selection shares its first 20 records. If the user selected every match, the list is shared instead.
- A form leaves out passwords, files and the fields you [hide from AI](resource-access.md#keep-fields-from-every-ai).
- A saved screen is shared by its ID, without its contents.

Each item may hold up to 256 KB, and a selection may name up to 1,000 records. A larger one is refused before the model sees it.

The assistant can read a shared form only if you [let AI create or update](resource-access.md#letting-ai-write-records) records of that resource. It may then suggest values for the form. **Accept** fills in one of them, and **Accept all** skips the fields the user changed in the meantime. Nothing is saved until the user saves the form.

### Returning to a conversation

The user opens **Conversations** at the top of the assistant to see their earlier ones, with the last used first. Choosing one shows its messages again, with the answer that is still being written, if any.

The menu beside each conversation has **Rename** and **Delete**. Deleting asks the user first, and can't be undone.

### Asking in a discussion

If a record has a [discussion](../panels/collaboration.md#discussions), your team may mention the assistant there, and everyone who can open the record reads the answer. You choose [which columns it reads](../panels/collaboration.md#assistant).

### Approving changes

The assistant never writes by itself. It shows what it wants to do, with the values or records involved, and waits for the user to choose **Approve** or **Decline**. If there are several proposals, the user may answer each one or use **Approve all** and **Decline all**. The assistant goes on once all of them have an answer.

A proposal shows the user what would change:

- It names up to ten records and counts the rest. If your records have similar names, give a table column a `cardDescription`, which appears below the name.
- If a secret field changes, it shows only the value the field would get.
- If it links records, it names the record they belong to and shows the values that the link would hold.
- It shows the [extra inputs](../forms/fields.md#extra-inputs) of a form too.

If a save deletes or detaches related records, the proposal says how many, such as "Delete 3 slots".

When the user approves, Halogen checks their permission again. It also checks that the records haven't changed since the assistant read them, unless the resource [doesn't check versions](../resources/editing-records.md). For an action, it does this only if you [require the version](../actions/results-and-undo.md#requiring-the-version-the-user-saw).

The change then runs once, on the same records the proposal listed. A record that matches the search only later isn't included.

A proposal lapses after one hour. If the user sends another message first, the open proposals are declined.

Some changes can be taken back. The proposal says so before the user decides, and offers **Undo** afterwards. This works for an action you marked as `undoable`, and for a [soft delete](../resources/deleting-records.md) if the user may restore the record.

**Undo** stays under the step for ten minutes. Once the user takes it, the step says so, such as "Ran Approve, undone". Records that changed after the run keep their values, and the step counts the ones that were put back, such as "Ran Approve, 3 of 5 undone". The text of the earlier answer stays as it was, but the model learns of the undo with the user's next message.

### Checking what the model received

Each answer lists the steps the assistant took. The user may open a step to see what was sent to the AI provider.

A message may hold up to 10,000 characters. With each message, the model receives up to 40 of the latest messages of the conversation, starting from one that the user wrote. Older messages stay in the panel, but the model doesn't see them.

## Limiting use and cost

You may limit how much each user asks and how long an answer may take:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Assistant\Assistant;

return Assistant::make()
    ->provider('anthropic')
    ->rateLimit(5)
    ->dailyTokenBudget(200_000)
    ->maxSteps(6)
    ->retention(30);
```

Each method replaces a default:

- `rateLimit` sets how many messages a user may send. The default is 10 per minute in each panel.
- `dailyTokenBudget` sets how many tokens a user may spend in a day. The default is 1,000,000.
- `maxSteps` sets how many times one answer may call the model, from 1 to 50. The default is 10.
- `retention` sets how long a conversation is kept after its last message. The default is 90 days, and the `halogen:prune` command deletes the old ones.

A user who reaches a limit is told so and may ask again later. The request gets the status `429`, with the seconds to wait in `Retry-After`.

Questions in a [discussion](../panels/collaboration.md#assistant) count toward these limits too.

The daily budget counts the tokens that your provider reports, in every panel and tenant together. It starts again at midnight in the panel's time zone, and deleting a conversation doesn't give tokens back. A budget of zero isn't allowed. To let users spend as much as they like, use `withoutDailyTokenBudget`.

Halogen checks the budget before each step, and lets a step that has started finish. A user with several answers running may therefore go over the budget by one step for each.

Panels whose guards use different user providers have separate budgets, because their users are different people.

To keep conversations for good, use `withoutRetention`.

Two limits can't be changed. An answer may use at most 20 tools, 8 of them in one step, and it stops after five minutes. The five minutes start again when the user approves a change. Changes that already ran before the answer stopped are kept.

An answer runs in the request that asked for it, and keeps a PHP worker busy until it ends, even if the user leaves the page. A page that is opened while an answer runs keeps a second worker busy to follow it. Each user may have three answers running and five pages following at the same time.

Set the time limit of your web server and PHP-FPM, such as `request_terminate_timeout`, above five minutes. Otherwise they may cut a long answer short.

## Setting the provider in code

### Using a gateway

If your company sends its AI traffic through a gateway, change the address of the provider in `config/ai.php`. If the file doesn't exist, `php artisan vendor:publish --provider="Laravel\Ai\AiServiceProvider"` writes it:

```php title="config/ai.php"
'anthropic' => [
    'driver' => 'anthropic',
    'key' => env('ANTHROPIC_API_KEY'),
    'url' => env('ANTHROPIC_URL', 'https://ai-gateway.example.com/v1'),
    'models' => ['text' => ['default' => 'claude-sonnet-5-5']],
],
```

The provider has these parts:

- `key` is your key. For OpenAI, the `openai` provider takes the same settings.
- `url` sets the address. By default, it is the address of Anthropic or OpenAI.
- `models` sets the model. By default, it is the one in the [table above](#providers).

### Using another service

Many services accept the same requests as OpenAI's Chat Completions. To use one, add a provider with the `openai-compatible` driver to `config/ai.php`. Name a model, because there is no default here. Then pass the provider's name to `provider`, as in `provider('groq-chat')`:

```php title="config/ai.php"
// Answers on Groq's endpoint, under the key that the app keeps for it.
'groq-chat' => [
    'driver' => 'openai-compatible',
    'url' => 'https://api.groq.com/openai/v1',
    'key' => env('GROQ_API_KEY'),
    'models' => ['text' => ['default' => 'openai/gpt-oss-120b']],
],
```

### Choosing a provider for each user

If different users need different models, pass a function to the `providerUsing` method. It runs for every message. Here, admins use Anthropic, and the rest of the team uses a server in the building:

```php title="app/Providers/AdminPanelProvider.php"
use App\Models\User;
use Halogen\Assistant\Assistant;
use Laravel\Ai\Ai;
use Laravel\Ai\Contracts\Providers\TextProvider;

// The questions of the rest of the team stay on the store's own server.
return Assistant::make()
    ->providerUsing(fn (User $user): TextProvider => Ai::textProvider($user->isAdmin() ? 'anthropic' : 'store'));
```

`Ai::textProvider` returns a provider of `config/ai.php` by its name. If each tenant has a key of its own, build the provider with `Ai::build`. To turn the assistant off for a user, return `null`. This is the server in the building:

```php title="config/ai.php"
'store' => [
    'driver' => 'openai-compatible',
    'url' => 'http://ollama.internal:11434/v1',
    'key' => env('OLLAMA_API_KEY', ''),
    'models' => ['text' => ['default' => 'llama3.3']],
],
```

### Writing your own provider

If none of these fits, you may write a gateway for Laravel's AI SDK. The assistant calls its `generateStreamStep` method, which receives the conversation and returns the answer piece by piece. This provider answers every message with a notice:

```php title="app/Ai/Paused.php"
use Generator;
use Illuminate\Support\Str;
use Laravel\Ai\Contracts\Gateway\StepTextGateway;
use Laravel\Ai\Contracts\Providers\TextProvider;
use Laravel\Ai\Gateway\StepContext;
use Laravel\Ai\Gateway\StepResponse;
use Laravel\Ai\Gateway\TextGenerationOptions;
use Laravel\Ai\Responses\Data\FinishReason;
use Laravel\Ai\Responses\Data\Meta;
use Laravel\Ai\Responses\Data\TextUsage;
use Laravel\Ai\Streaming\Events\TextDelta;

/** Answers every message with a notice while the store renews its contract with its AI provider. */
final class Paused implements StepTextGateway
{
    private const string NOTICE = 'The assistant is paused until Monday.';

    public function generateStreamStep(string $invocationId, TextProvider $provider, string $model, ?string $instructions, array $messages, array $tools, ?array $schema, ?TextGenerationOptions $options, ?int $timeout, StepContext $stepContext): Generator
    {
        yield new TextDelta((string) Str::uuid7(), 'notice', self::NOTICE, now()->getTimestamp());

        return $this->notice();
    }

    public function generateTextStep(TextProvider $provider, string $model, ?string $instructions, array $messages, array $tools, ?array $schema, ?TextGenerationOptions $options, ?int $timeout, StepContext $stepContext): StepResponse
    {
        return $this->notice();
    }

    private function notice(): StepResponse
    {
        return new StepResponse(self::NOTICE, [], FinishReason::Stop, new TextUsage(0, 0), new Meta('paused', 'paused'));
    }
}
```

Implement `StepTextGateway`. Yield a `TextDelta` for each piece of text, then return a `StepResponse` with the whole text, the tool calls and the tokens. Then register the gateway as a driver in a service provider, which `php artisan make:provider PausedServiceProvider` creates. Add a provider with this driver to `config/ai.php`:

```php title="app/Providers/PausedServiceProvider.php"
use App\Ai\Paused;
use Illuminate\Contracts\Events\Dispatcher;
use Illuminate\Foundation\Application;
use Illuminate\Support\ServiceProvider;
use Laravel\Ai\Ai;
use Laravel\Ai\Contracts\Providers\TextProvider;
use Laravel\Ai\Providers\OpenAiCompatibleProvider;

final class PausedServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Ai::extend('paused', fn (Application $app, array $config): TextProvider => (new OpenAiCompatibleProvider($config, $app->make(Dispatcher::class)))
            ->useTextGateway(new Paused));
    }
}
```

```php title="config/ai.php"
'paused' => [
    'driver' => 'paused',
    'key' => '',
    'models' => ['text' => ['default' => 'notice']],
],
```

To use it, name it with `provider('paused')`.

## Available methods

The first is a method of the panel. The others belong to the assistant.

| Option | Method | Does |
|---|---|---|
| Assistant | `Panel::assistant`, `Assistant::make` | Adds the assistant to the panel. |

| Who may use it | `visibleFor` | Limits the assistant to some users. |
| First screen | `description`, `suggestions`, `suggestionsUsing` | Sets the text and up to four questions of an empty conversation. |
| Instructions | `instructions` | Explains your business to the model. |
| Shortcut | `keyBindings` | Replaces `Cmd+J` and `Ctrl+J`. |
| Actions | `action` | Opens an action of a page or the panel. |
| Messages | `rateLimit` | Limits the messages of each user, 10 per minute by default. |
| Tokens | `dailyTokenBudget`, `withoutDailyTokenBudget` | Changes or removes the daily budget of 1,000,000 tokens. |
| Steps | `maxSteps` | Limits the model calls of one answer, 10 by default. |
| History | `retention`, `withoutRetention` | Sets how long conversations are kept, 90 days by default. |
| Provider | `provider`, `providerUsing` | Sets the provider for everyone or for each user. |


| Screens | `shareScreensFor`, `widget` | See [Assistant Screens](assistant-screens.md). |
