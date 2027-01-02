<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Accounts\Impersonation;
use Halogen\Accounts\MultiFactor\AppFactor;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Accounts\PasswordConfirmation;
use Halogen\Action\HasDefinition;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Appearance\Stylesheet;
use Halogen\Appearance\ThemeCheck;
use Halogen\AssetModule;
use Halogen\Assistant\ProviderSource;
use Halogen\Broadcasting\Channels;
use Halogen\Declarations;
use Halogen\Discussions\AnswerQuestion;
use Halogen\Discussions\DeliverMessage;
use Halogen\Discussions\DiscussionReason;
use Halogen\Discussions\DiscussionUsers;
use Halogen\Events\NotificationBroadcast;
use Halogen\Events\RecordsChanged;
use Halogen\HookComponent;
use Halogen\Icons\IconSet;
use Halogen\InvalidDeclarations;
use Halogen\Notifications\StoredNotification;
use Halogen\PanelChecks;
use Halogen\PanelDefinition;
use Halogen\PanelPage;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Renderer;
use Halogen\Resource;
use Halogen\Runs\ActionRun;
use Halogen\Schema\GlobalSearchResult;
use Halogen\Schema\GlobalSearchResultGroup;
use Halogen\Schema\IconAlias;
use Halogen\Stores\RecordStore;
use Halogen\Tenancy\Tenant;
use Halogen\Theme;
use Illuminate\Auth\SessionGuard;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Events\Dispatcher;
use Illuminate\Contracts\Session\Session;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Str;
use Illuminate\Support\Testing\Fakes\PendingBatchFake;
use Illuminate\Testing\TestResponse;
use LogicException;
use PHPUnit\Framework\Assert;

trait InteractsWithPanels
{
    /** Asserts that the panel's activity log has an entry of the event, an action's name or one of the panel's such as `updated`. */
    public static function assertActivityLogged(string $event, ?Model $record = null, ?Authenticatable $by = null, string $panel = 'admin'): void
    {
        Assert::assertTrue(self::activity($event, $record, $by, $panel)->exists(), "The [{$panel}] panel logged no [{$event}] of these.");
    }

    public static function assertActivityNotLogged(string $event, ?Model $record = null, ?Authenticatable $by = null, string $panel = 'admin'): void
    {
        Assert::assertFalse(self::activity($event, $record, $by, $panel)->exists(), "The [{$panel}] panel logged [{$event}].");
    }

    /** @return Builder<ActivityLogEntry> */
    private static function activity(string $event, ?Model $record, ?Authenticatable $by, string $panel): Builder
    {
        $definition = app(Panels::class)->get($panel);
        $log = $definition->activityLog ?? throw new LogicException("The [{$panel}] panel keeps no activity log: add activityLog() to it.");
        $query = $log->model::query()->where('panel', $panel)->where('event', $event);
        if ($record !== null) {
            $resources = array_filter(PanelResources::build($definition, app()), fn (Resource $resource): bool => $record instanceof ($resource->model()));
            $query->whereIn('resource', array_values(array_map(fn (Resource $resource): string => $resource->path(), $resources)))->where('record_key', $record->getKey());
        }

        return $by === null ? $query : $query->where('user_id', $by->getAuthIdentifier());
    }

    /**
     * The panel, to visit its pages and to run its actions: `$this->panel()->resource(PostResource::class)->index()`.
     *
     * @param  (Model&Tenant)|null  $tenant  The one whose pages the test visits, on a panel that has tenants.
     */
    public function panel(string $id = 'admin', (Model&Tenant)|null $tenant = null): PanelTester
    {
        return new PanelTester(app(Panels::class)->get($id), $tenant, fn (string $method, string $url, array $input, array $headers): TestResponse => $this->json($method, $url, $input, $headers), $this->actingAs(...));
    }

    /** Answers for the assistant with a script in place of its provider, one reply for each step. */
    public function fakeAssistant(Reply ...$script): FakeAssistant
    {
        $fake = new FakeAssistant(app(Dispatcher::class), ...$script);
        app()->instance(ProviderSource::class, $fake);
        $this->beforeApplicationDestroyed($fake->assertScripted(...));

        return $fake;
    }

    /**
     * Has the browser pass the second factor of the user whom `actingAs()` logs in.
     *
     * @return $this
     */
    public function withSecondFactorPassed(Authenticatable $user, ?string $guard = null): static
    {
        return $this->withSession(SecondFactorSession::passed($guard ?? Auth::getDefaultDriver(), $user));
    }

    /**
     * Has the user whom `actingAs()` logs in confirm their password, or their second factor, just before.
     *
     * @return $this
     */
    public function withPasswordConfirmed(Authenticatable $user, ?string $guard = null): static
    {
        return $this->withSession(PasswordConfirmation::confirmed($guard ?? Auth::getDefaultDriver(), $user->getAuthIdentifier()));
    }

    /**
     * Has another act as the user whom `actingAs()` logs in, in a panel with `impersonation()`.
     *
     * @return $this
     */
    public function impersonatedBy(Authenticatable $impersonator, string $panel = 'admin'): static
    {
        $definition = app(Panels::class)->get($panel);
        $guard = Auth::guard($definition->guard);
        $user = $guard->user() ?? throw new LogicException('impersonatedBy() needs the user whom the other acts as: log them in with `actingAs()` first.');
        if (! $guard instanceof SessionGuard) {
            throw new LogicException("The [{$panel}] panel needs a guard of the `session` driver.");
        }

        return $this->withSession(Impersonation::seeded($definition, $guard, $impersonator, $user));
    }

    /** Asserts that the user acts as the one logged in after the last request. */
    public static function assertImpersonatedBy(Authenticatable $impersonator, string $panel = 'admin'): void
    {
        $id = $impersonator->getAuthIdentifier();
        Assert::assertSame(is_scalar($id) ? (string) $id : '', self::impersonator($panel), "The user doesn't act as the one logged in to the [{$panel}] panel.");
    }

    public static function assertNotImpersonating(string $panel = 'admin'): void
    {
        Assert::assertNull(self::impersonator($panel), "A user acts as the one logged in to the [{$panel}] panel.");
    }

    private static function impersonator(string $panel): ?string
    {
        return Impersonation::by(app(Panels::class)->get($panel)->guard, app(Session::class));
    }

    /** The code that the user's authenticator app shows. */
    public static function appAuthenticationCode(Authenticatable $user, string $panel = 'admin'): string
    {
        return app(AppFactor::class, ['panel' => app(Panels::class)->get($panel)])->current($user);
    }

    /**
     * Asserts that the provider has a group of these results, in their order.
     *
     * @param  list<GlobalSearchResultGroup>  $groups  What `panel()->globalSearch()` found.
     * @param  string  $provider  Its ID.
     */
    public static function assertGlobalSearchProviderResults(array $groups, string $provider, string ...$titles): void
    {
        $found = array_find($groups, fn (GlobalSearchResultGroup $group): bool => $group->provider === $provider);
        Assert::assertNotNull($found, "The global search provider [{$provider}] found nothing.");
        Assert::assertSame(array_values($titles), array_map(fn (GlobalSearchResult $result): string => $result->title, $found->results), "The global search provider [{$provider}] found other results.");
    }

    /** Asserts that `Notification::fake()` kept a message of the title for the user's bell. */
    public static function assertDatabaseNotificationSent(Model $user, string $title): void
    {
        Notification::assertSentTo($user, StoredNotification::class, fn (StoredNotification $sent): bool => ($sent->message['title'] ?? null) === $title);
    }

    public static function assertDatabaseNotificationNotSent(Model $user): void
    {
        Notification::assertNotSentTo($user, StoredNotification::class);
    }

    /**
     * Asserts that `Bus::fake()` kept a run of a queued action.
     *
     * @param  class-string<\Halogen\Resource<*>|PanelPage>  $on  The resource or the page that the action is on.
     * @param  class-string<HasDefinition<*, *>>|string  $action
     * @param  int|null  $jobs  How many: one for each 100 records of a selection, or a single one.
     */
    public static function assertActionQueued(string $on, string $action, ?int $jobs = null): void
    {
        $names = array_map(fn (Resource $place): string => ActionRun::nameOf($place->declaredPath(), WireNames::action($action)), self::placed($on));
        Bus::assertBatched(fn (PendingBatchFake $batch): bool => in_array($batch->name, $names, true) && ($jobs === null || $batch->jobs->count() === $jobs));
    }

    /**
     * Asserts that the panel told the open pages of a write of the record, once `Event::fake([RecordsChanged::class])` keeps
     * the event. A fake of every event would keep the write's own from the panel too.
     *
     * @param  class-string<\Halogen\Resource<*>>  $on
     */
    public static function assertRecordBroadcast(string $on, Model $record): void
    {
        $slugs = array_map(fn (Resource $resource): ?string => $resource->around($record)?->path(), self::placed($on));
        Event::assertDispatched(RecordsChanged::class, fn (RecordsChanged $sent): bool => in_array($sent->resource, $slugs, true) && in_array($record->getKey(), $sent->keys, false));
    }

    /** Asserts that `Bus::fake()` kept a message of a discussion for the user, for the reason. */
    public static function assertDiscussionDelivered(Model&Authenticatable $user, DiscussionReason $reason): void
    {
        Bus::assertDispatched(DeliverMessage::class, fn (DeliverMessage $job): bool => (string) $job->delivery->user === DiscussionUsers::keyOf($user) && $job->delivery->reason === $reason);
    }

    public static function assertDiscussionNotDelivered(Model&Authenticatable $user): void
    {
        Bus::assertNotDispatched(DeliverMessage::class, fn (DeliverMessage $job): bool => (string) $job->delivery->user === DiscussionUsers::keyOf($user));
    }

    /** Asserts that `Bus::fake()` kept a question to the assistant in the record's discussion, of the user's. */
    public static function assertAssistantAsked(Model $record, Model&Authenticatable $asker): void
    {
        Bus::assertDispatched(AnswerQuestion::class, fn (AnswerQuestion $job): bool => $job->question->key === WireNames::key($record) && (string) $job->question->user === DiscussionUsers::keyOf($asker));
    }

    public static function assertAssistantNotAsked(): void
    {
        Bus::assertNotDispatched(AnswerQuestion::class);
    }

    /**
     * The resource or the page as each panel that has it places it.
     *
     * @param  class-string<\Halogen\Resource<*>|PanelPage>  $class
     * @return list<\Halogen\Resource<Model>>
     */
    private static function placed(string $class): array
    {
        return array_values(array_filter(array_map(fn (PanelDefinition $panel): ?Resource => PanelResources::build($panel, app())[$class] ?? null, app(Panels::class)->all())));
    }

    /** Asserts that `Event::fake([NotificationBroadcast::class])` kept a toast of the title for the user's open pages. */
    public static function assertNotificationBroadcast(Model&Authenticatable $user, string $title): void
    {
        $channel = Channels::user(app(Panels::class), $user);
        Event::assertDispatched(NotificationBroadcast::class, fn (NotificationBroadcast $sent): bool => $sent->channel === $channel && ($sent->message['title'] ?? null) === $title);
    }

    /** Checks what the panel declares against its models, its policies and the migrated database. */
    public static function assertPanelBoots(string $panel = 'admin'): void
    {
        self::booted($panel);
    }

    /**
     * Checks a plugin on a panel that adds it: the panel boots, and what `props()` gives each component of the plugin's modules
     * is what the component's `<name>.schema.json` describes.
     *
     * @param  string  $plugin  Its ID.
     * @param  string|null  $schemas  The directory of those files, such as the package's `resources/js/halogen`. A plugin that shows no component of its own needs none.
     */
    public static function assertPluginConforms(string $plugin, ?string $schemas = null, string $panel = 'admin'): void
    {
        $definition = app(Panels::class)->get($panel);
        Assert::assertArrayHasKey($plugin, $definition->plugins->all, "The [{$panel}] panel has no plugin [{$plugin}]: add it with plugins().");
        $modules = array_filter($definition->assetModules, fn (AssetModule $module): bool => $module->plugin === $plugin);
        $components = array_merge([], ...array_map(fn (AssetModule $module): array => $module->components, array_values($modules)));
        $problems = [];
        // A place of the layout shows them as they are, unless `propsUsing()` works them out for a page.
        $hooks = array_filter($definition->extensions->hooks, fn (HookComponent $hook): bool => $hook->propsUsing === null);
        $placed = array_map(fn (HookComponent $hook): array => ['at' => "renderHooks() at [{$hook->hook->value}]", 'component' => $hook->component, 'props' => $hook->props], array_values($hooks));
        foreach ([...self::booted($panel)->shownProps(), ...$placed] as ['at' => $at, 'component' => $component, 'props' => $props]) {
            if (! in_array($component, $components, true)) {
                continue;
            }
            $file = $schemas.'/'.Str::kebab($component).'.schema.json';
            $problems[] = $schemas !== null && is_file($file)
                ? ContractValidator::describes($file, json_decode(json_encode((object) $props, JSON_THROW_ON_ERROR)), "the props of [{$component}] in {$at}")
                : ["{$at} shows the component [{$component}], and ".($schemas === null ? 'the assertion was given no directory of schemas, with the ' : "[{$schemas}] has no ").basename($file).' that describes its props.'];
        }
        self::assertNothing("The plugin [{$plugin}] doesn't conform:", array_merge([], ...$problems));
    }

    /**
     * Checks that a renderer keeps the renderer contract: its bundle has every file, page and shared module, built for this
     * Halogen's version of the schema, and its package every stub that a generator writes from.
     *
     * @param  class-string<Renderer>  $renderer
     */
    public static function assertRendererConforms(string $renderer): void
    {
        self::assertNothing("The renderer [{$renderer}] doesn't conform:", new RendererConformance(new $renderer)->problems());
    }

    /**
     * Checks a theme as its package ships it: it loads its own files alone, sets the tokens and styles the hooks of the version
     * of the theme contract that it follows, and keeps the contrast rules over the renderer's stylesheet in light and dark mode
     * and in every density.
     *
     * @param  class-string<Renderer>  $renderer
     */
    public static function assertThemeConforms(Theme $theme, string $renderer): void
    {
        $base = (string) file_get_contents((new $renderer)->bundle()->directory.'/app.css');
        self::assertNothing("The theme [{$theme->id}] doesn't conform:", ThemeCheck::problems($theme, [Stylesheet::parse($base)]));
    }

    /** Checks an icon set as its package ships it: it keeps the rules that a panel boots on, and draws every place where a panel shows an icon of its own. */
    public static function assertIconSetConforms(IconSet $icons): void
    {
        self::assertNothing("The icon set [{$icons->id}] doesn't conform:", [
            ...array_map(fn (string $rule): string => IconSet::RULES[$rule], $icons->problems()),
            ...array_map(fn (IconAlias $place): string => "it gives IconAlias::{$place->name} no icon that it draws, so the place keeps the renderer's own.", $icons->uncovered()),
        ]);
    }

    /**
     * Checks that a record store does what a resource relies on, for the user whom `actingAs()` logs in: its pages repeat and
     * miss no record, it finds what it lists, and it refuses a stale save. It creates, updates and deletes a record.
     *
     * @template TRecord of Model
     *
     * @param  RecordStore<TRecord>  $store
     */
    public static function assertStoreConforms(RecordStore $store, StoreFixtures $fixtures): void
    {
        new StoreConformance($store, $fixtures)->check();
    }

    /** @param list<string> $problems */
    private static function assertNothing(string $title, array $problems): void
    {
        Assert::assertSame([], $problems, implode("\n- ", [$title, ...$problems]));
    }

    private static function booted(string $panel): Declarations
    {
        [$declarations, $problems] = [null, ''];
        try {
            $definition = app(Panels::class)->get($panel);
            $declarations = app(PanelChecks::class)->run($definition, PanelResources::build($definition, app()), withSchema: true);
        } catch (InvalidDeclarations $invalid) {
            $problems = $invalid->getMessage();
        }
        Assert::assertNotNull($declarations, $problems);

        return $declarations;
    }
}
