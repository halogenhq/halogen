<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Accounts\AccountProblems;
use Halogen\Accounts\AccountResource;
use Halogen\Declarations;
use Halogen\Http\AssetModules;
use Halogen\Http\UserNotifications;
use Halogen\I18n\Catalogs;
use Halogen\InvalidDeclarations;
use Halogen\Navigation\NavigationProblems;
use Halogen\Notifications\StoredNotification;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Transfers\TransferProblems;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Notification;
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

    /** Asserts that `Notification::fake()` kept a message of the title for the user's bell. */
    public static function assertDatabaseNotificationSent(Model $user, string $title): void
    {
        Notification::assertSentTo($user, StoredNotification::class, fn (StoredNotification $sent): bool => ($sent->message['title'] ?? null) === $title);
    }

    public static function assertDatabaseNotificationNotSent(Model $user): void
    {
        Notification::assertNotSentTo($user, StoredNotification::class);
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
                ...$definition->look->fileProblems(),
                ...app(UserNotifications::class)->problems($definition),
                ...app(TransferProblems::class)->declared($definition, $resources),
                ...app(TransferProblems::class)->migrated($definition, $resources),
            ], $modules, $definition->filesDisk, $definition->look->colors()->registered());
        } catch (InvalidDeclarations $invalid) {
            $problems = $invalid->getMessage();
        }
        Assert::assertSame('', $problems, $problems);
    }
}
