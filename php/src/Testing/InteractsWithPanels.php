<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Accounts\AccountProblems;
use Halogen\Accounts\AccountResource;
use Halogen\Accounts\MultiFactor\AppFactor;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Action\HasDefinition;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\ActivityLog\ActivityProblems;
use Halogen\Broadcasting\Channels;
use Halogen\Collaboration\CollaborationProblems;
use Halogen\Declarations;
use Halogen\Discussions\DeliverMessage;
use Halogen\Discussions\DiscussionReason;
use Halogen\Discussions\DiscussionUsers;
use Halogen\Events\NotificationBroadcast;
use Halogen\Events\RecordsChanged;
use Halogen\GlobalSearch\PaletteProblems;
use Halogen\Http\AssetModules;
use Halogen\Http\PanelStylesheets;
use Halogen\Http\RenderHooks;
use Halogen\Http\UserNotifications;
use Halogen\I18n\Catalogs;
use Halogen\InvalidDeclarations;
use Halogen\Navigation\NavigationProblems;
use Halogen\Notifications\StoredNotification;
use Halogen\PanelDefinition;
use Halogen\PanelPage;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Runs\ActionRun;
use Halogen\Tenancy\TenancyProblems;
use Halogen\Tenancy\Tenant;
use Halogen\Transfers\TransferProblems;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Notification;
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
        $log = $definition->activityLog ?? throw new LogicException("The [{$panel}] panel keeps no activityLog().");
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
        return new PanelTester(app(Panels::class)->get($id), $tenant, fn (string $method, string $url, array $input, array $headers): TestResponse => $this->json($method, $url, $input, $headers));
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

    /** The code that the user's authenticator app shows. */
    public static function appAuthenticationCode(Authenticatable $user, string $panel = 'admin'): string
    {
        return app(AppFactor::class, ['panel' => app(Panels::class)->get($panel)])->current($user);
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
        $problems = '';
        try {
            $definition = app(Panels::class)->get($panel);
            $resources = PanelResources::build($definition, app());
            $modules = new AssetModules($definition);
            app(Declarations::class)->checkWithSchema([...$resources, ...AccountResource::of($definition, app())], $definition->tenant, [
                ...AccountProblems::of($definition),
                ...PaletteProblems::of($definition, app()),
                ...app(Catalogs::class)->problems($definition),
                ...NavigationProblems::of($definition, $resources),
                ...CollaborationProblems::of($definition, $resources),
                ...CollaborationProblems::migrated($definition),
                ...$modules->problems(),
                ...$definition->look->fileProblems(),
                ...(new PanelStylesheets($definition))->problems(),
                ...RenderHooks::problems($definition, $modules),
                ...app(UserNotifications::class)->problems($definition),
                ...app()->make(TenancyProblems::class, ['panel' => $definition])->problems(),
                ...app(TransferProblems::class)->declared($definition, $resources),
                ...app(TransferProblems::class)->migrated($definition, $resources),
                ...app(ActivityProblems::class)->declared($definition, $resources),
                ...app(ActivityProblems::class)->migrated($definition),
            ], $modules, $definition->filesDisk, $definition->notifications->isStored, $definition->allowsPublicFilesDisk, $definition->look->colors()->registered(), $definition->accounts->impersonates ? $definition->userModel() : null);
        } catch (InvalidDeclarations $invalid) {
            $problems = $invalid->getMessage();
        }
        Assert::assertSame('', $problems, $problems);
    }
}
