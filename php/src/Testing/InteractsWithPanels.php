<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Accounts\AccountProblems;
use Halogen\Accounts\AccountResource;
use Halogen\Accounts\MultiFactor\AppFactor;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Action\HasDefinition;
use Halogen\Broadcasting\Channels;
use Halogen\Declarations;
use Halogen\Events\NotificationBroadcast;
use Halogen\Events\RecordsChanged;
use Halogen\Http\AssetModules;
use Halogen\Http\PageResource;
use Halogen\Http\UserNotifications;
use Halogen\I18n\Catalogs;
use Halogen\InvalidDeclarations;
use Halogen\Navigation\NavigationProblems;
use Halogen\Notifications\StoredNotification;
use Halogen\PanelPage;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Runs\ActionRun;
use Halogen\Transfers\TransferProblems;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Testing\Fakes\PendingBatchFake;
use Illuminate\Testing\TestResponse;
use PHPUnit\Framework\Assert;

trait InteractsWithPanels
{
    /**
     * The panel, to visit its pages and to run its actions: `$this->panel()->resource(PostResource::class)->index()`.
     *
     * @param  Model|null  $tenant  The one whose pages the test visits, on a panel that has tenants.
     */
    public function panel(string $id = 'admin', ?Model $tenant = null): PanelTester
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
        /** @var \Halogen\Resource<*>|PanelPage $place */
        $place = app($on);
        $name = ActionRun::nameOf(($place instanceof PanelPage ? new PageResource($place) : $place)->path(), WireNames::action($action));
        Bus::assertBatched(fn (PendingBatchFake $batch): bool => $batch->name === $name && ($jobs === null || $batch->jobs->count() === $jobs));
    }

    /**
     * Asserts that the panel told the open pages of a write of the record, once `Event::fake([RecordsChanged::class])` keeps
     * the event. A fake of every event would keep the write's own from the panel too.
     *
     * @param  class-string<\Halogen\Resource<*>>  $on
     */
    public static function assertRecordBroadcast(string $on, Model $record): void
    {
        /** @var \Halogen\Resource<*> $resource */
        $resource = app($on);
        $slug = $resource->path();
        Event::assertDispatched(RecordsChanged::class, fn (RecordsChanged $sent): bool => $sent->resource === $slug && in_array($record->getKey(), $sent->keys, false));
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
                ...app(Catalogs::class)->problems($definition),
                ...NavigationProblems::of($definition, $resources),
                ...$modules->problems(),
                ...app(UserNotifications::class)->problems($definition),
                ...app(TransferProblems::class)->declared($definition, $resources),
                ...app(TransferProblems::class)->migrated($definition, $resources),
            ], $modules, $definition->filesDisk, $definition->notifications->isStored);
        } catch (InvalidDeclarations $invalid) {
            $problems = $invalid->getMessage();
        }
        Assert::assertSame('', $problems, $problems);
    }
}
