<?php

declare(strict_types=1);

use App\Admin;
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Enums\Role;
use App\Models\User;
use Docs\Integrations\OrderResource;
use Docs\Integrations\Snippets;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Assistant\Assistant;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\Schema\AiScope;
use Tests\ServesPanel;
use Tests\TestCase;

pest()->extend(TestCase::class)->in('.');

// Where the preview that the docs draw of a sample is frozen.
function scene(string $id): string
{
    return dirname(__DIR__, 4)."/conformance/previews/{$id}.json";
}

/** @return array<array-key, mixed> */
function decoded(mixed $value): array
{
    /** @var array<array-key, mixed> */
    return json_decode((string) json_encode($value), associative: true);
}

// In PHP a status brings its own color, which the samples of the other languages ask for. This takes off the colors that
// the preview doesn't show.
/**
 * @param  array<array-key, mixed>  $built
 * @return array<array-key, mixed>
 */
function drawnAs(mixed $scene, array $built): array
{
    $scene = is_array($scene) ? $scene : [];
    foreach ($built as $key => $value) {
        if (in_array($key, ['color', 'colors'], true) && ! isset($scene[$key])) {
            unset($built[$key]);
        } elseif (is_array($value)) {
            $built[$key] = drawnAs($scene[$key] ?? null, $value);
        }
    }

    return $built;
}

function member(Role $role): User
{
    return User::query()->where('role', $role)->oldest('id')->firstOrFail();
}

/** @param class-string<Halogen\Resource<*>> $resource */
function servesTransfers(string $resource): void
{
    ServesPanel::serve(ServesPanel::panel()->databaseNotifications()->resources([$resource]));
}

// Where the button of the toast that the last request flashed goes.
function toastButton(): string
{
    /** @var string */
    return data_get(session('inertia.flash_data'), 'toasts.0.actions.0.runUrl');
}

/**
 * Serves the panel to scripts and AI clients, with all that the form of an order chooses from.
 *
 * @param  class-string<Halogen\Resource<*>>  $orders
 */
function servesPrograms(Panel $panel, string $orders = OrderResource::class): void
{
    ServesPanel::serve($panel->databaseNotifications()->resources([$orders, CustomerResource::class, OrderItemResource::class, ProductResource::class, CategoryResource::class, TagResource::class]));
}

function servesAssistant(): void
{
    servesPrograms(ServesPanel::panel()->assistant(Assistant::make()), Admin\OrderResource::class);
}

function servesOrdersToPrograms(): void
{
    servesPrograms(Snippets::api()->mcp(Mcp::make()));
}

function granted(Role $role, AiScope ...$scopes): string
{
    return app(AccessTokens::class)->create('admin', member($role), 'A script', Grant::make(...[...$scopes, AiScope::Read]))->plainText;
}

/**
 * Serves the samples with Shop's resources of the other models, which their fields choose records of.
 *
 * @param  class-string<Halogen\Resource<*>>  ...$samples
 */
function serveWithShop(string ...$samples): void
{
    $models = array_map(function (string $class): string {
        /** @var Halogen\Resource<*> $sample */
        $sample = app()->make($class);

        return $sample->model();
    }, $samples);
    $others = array_filter(
        [Admin\OrderResource::class, CustomerResource::class, ProductResource::class, CategoryResource::class, OrderItemResource::class, TagResource::class],
        fn (string $class): bool => ! in_array((new $class)->model(), $models, true),
    );
    ServesPanel::serve(ServesPanel::panel()->resources(array_values([...$samples, ...$others])));
}
