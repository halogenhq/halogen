<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Enums\Role;
use Docs\Integrations\Assistant\AppServiceProvider;
use Docs\Integrations\Assistant\PausedServiceProvider;
use Docs\Integrations\Assistant\ScreenServiceProvider;
use Docs\Integrations\Assistant\Snippets;
use Halogen\Assistant\Assistant;
use Halogen\Panel;
use Halogen\Schema\MessageStatus;
use Halogen\Screens\StoredScreen;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Http;
use Laravel\Ai\Ai;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\get;

// The samples of docs/ai-and-api/assistant.md and assistant-screens.md.

beforeEach(function () {
    /** @var array{providers: array<string, array<string, mixed>>} $sample */
    $sample = require dirname(__DIR__).'/docs/app/Integrations/Assistant/config/ai.php';
    config(['ai.providers' => [...config()->array('ai.providers'), ...$sample['providers']], 'ai.providers.anthropic.key' => 'a-key']);
    foreach ([AppServiceProvider::class, ScreenServiceProvider::class, PausedServiceProvider::class, Docs\Widgets\AppServiceProvider::class] as $provider) {
        app()->register($provider);
    }
});

it('turns the assistant on', function (Panel $panel) {
    ServesPanel::serve($panel);
    ServesPanel::signIn(Role::Admin);

    expect(get('/admin/orders')->assertOk()->inertiaProps('panel.assistant'))->toBeArray();
})->with([
    'with questions' => fn (): Panel => Snippets::turnOn(serving()),
    'for some users' => fn (): Panel => serving(Snippets::visibleFor()),
    'with each user\'s questions' => fn (): Panel => serving(Snippets::suggestions()),
    'by other keys' => fn (): Panel => serving(Snippets::keyBindings()),
    'within limits' => fn (): Panel => serving(Snippets::limits()),
    'with each user\'s provider' => fn (): Panel => serving(Snippets::eachUser()),
    'with screens' => fn (): Panel => Snippets::screens(serving()),
    'with a widget for some' => fn (): Panel => serving(Snippets::limitedWidget()),
]);

function serving(?Assistant $assistant = null): Panel
{
    $panel = ServesPanel::panel()->resources([OrderResource::class, CustomerResource::class, OrderItemResource::class, ProductResource::class, CategoryResource::class, TagResource::class]);

    return $assistant === null ? $panel : $panel->assistant($assistant);
}

it('opens to the admins alone', function () {
    ServesPanel::serve(serving(Snippets::visibleFor()));
    ServesPanel::signIn(Role::Staff);

    expect(get('/admin/orders')->assertOk()->inertiaProps('panel.assistant'))->toBeNull();
});

it('starts each role with questions of its own', function (Role $role, string $question) {
    ServesPanel::serve(serving(Snippets::suggestions()));
    ServesPanel::signIn($role);

    expect(get('/admin/orders')->inertiaProps('panel.assistant.suggestions.0'))->toBe($question);
})->with([[Role::Admin, 'How did sales go this week?'], [Role::Staff, 'Which orders wait to ship?']]);

it('shows the revenue to the admins alone', function () {
    /** @var TestCase $this */
    ServesPanel::serve(serving(Snippets::limitedWidget()));
    $screen = ['title' => 'Revenue', 'parts' => [['type' => 'widget', 'widget' => 'revenue-per-week']]];

    $this->panel()->resolveScreen(member(Role::Admin), $screen)->assertResolved();
    $this->panel()->resolveScreen(member(Role::Staff), $screen)->assertFault('parts[0].widget', 'No widget `revenue-per-week` is open to you.');
});

it('lets the admins share a screen', function () {
    ServesPanel::serve(Snippets::screens(serving()));
    ServesPanel::signIn(Role::Admin);
    expect(get('/admin/screens')->assertOk()->inertiaProps('panel.assistant.canShareScreens'))->toBeTrue();

    ServesPanel::signIn(Role::Staff);
    expect(get('/admin/screens')->assertOk()->inertiaProps('panel.assistant.canShareScreens'))->not->toBeTrue();
});

it('opens a screen saved in 0.7 with its tab after the migration, which can be undone', function () {
    ServesPanel::serve(Snippets::screens(serving()));
    $owner = member(Role::Staff);
    $before = ['title' => 'Today', 'parts' => [
        ['type' => 'table', 'resource' => 'orders', 'read' => 'pending'],
        ['type' => 'stats', 'stats' => [['label' => 'To restock', 'resource' => 'products', 'read' => 'low-stock', 'aggregate' => 'count']]],
    ]];
    $screen = StoredScreen::query()->create(['panel' => 'admin', 'user_id' => $owner->id, 'title' => 'Today', 'shared' => false, 'pinned' => false, 'screen' => $before]);
    $migration = ['--path' => dirname(__DIR__).'/docs/database/samples/2026_12_26_090000_name_tabs_and_lenses_apart.php', '--realpath' => true];

    Artisan::call('migrate', $migration);

    ServesPanel::signIn(Role::Staff);
    expect($screen->refresh()->screen)->toHaveKey('parts.0.tab', 'pending')->toHaveKey('parts.1.stats.0.lens', 'low-stock')
        ->and(get("/admin/screens/{$screen->id}")->assertOk()->inertiaProps('view.parts.0.listUrl'))->toEndWith('/admin/orders?tab=pending');

    Artisan::call('migrate:rollback', [...$migration, '--step' => 1]);
    expect($screen->refresh()->screen)->toEqual($before);
});

it('asks the gateway for a model', function () {
    /** @var TestCase $this */
    Http::fake(['https://ai-gateway.example.com/v1/*' => Http::response('', 401)]);
    ServesPanel::serve(serving(Snippets::limits()));
    ServesPanel::signIn(Role::Admin);

    $this->panel()->assistant()->send('Hello')->assertStatus(MessageStatus::Failed);
    Http::assertSent(fn (Request $request): bool => $request['model'] === 'claude-sonnet-5-5' && $request->hasHeader('x-api-key', 'a-key'));
});

it('answers with a notice from a provider of the application\'s own', function () {
    /** @var TestCase $this */
    ServesPanel::serve(serving(Assistant::make()->provider('paused')));
    ServesPanel::signIn(Role::Staff);

    $this->panel()->assistant()->send('Hello')->assertStatus(MessageStatus::Completed)->assertText('The assistant is paused until Monday.');
});

it('sends the questions of the staff to the store\'s own server', function () {
    /** @var TestCase $this */
    Http::fake(['http://ollama.internal:11434/v1/*' => Http::response('', 401), 'https://ai-gateway.example.com/v1/*' => Http::response('', 401)]);
    ServesPanel::serve(serving(Snippets::eachUser()));
    ServesPanel::signIn(Role::Staff);
    $this->panel()->assistant()->send('Hello');
    Http::assertSentCount(1);
    Http::assertSent(fn (Request $request): bool => str_starts_with($request->url(), 'http://ollama.internal') && $request['model'] === 'llama3.3');
});

it('names Groq as any service that answers as OpenAI does', function () {
    expect(Ai::textProvider('groq-chat')->defaultTextModel())->toBe('openai/gpt-oss-120b')->and(Ai::textProvider('groq-chat')->driver())->toBe('openai-compatible');
});
