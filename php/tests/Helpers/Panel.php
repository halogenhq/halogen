<?php

declare(strict_types=1);

use Halogen\Declarations;
use Halogen\Http\AssetModules;
use Halogen\Http\Bundle;
use Halogen\Http\EntityTag;
use Halogen\InvalidDeclarations;
use Halogen\Panel;
use Halogen\Panels;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Sleep;
use Illuminate\Support\Str;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\get;
use function Pest\Laravel\withCookie;
use function Pest\Laravel\withCredentials;

function version(string $panel = 'admin'): string
{
    $definition = app(Panels::class)->get($panel);

    return (new Bundle($definition))->version().(new AssetModules($definition))->version();
}

/** A record's version as the browser gets it. */
function etag(Model|int|string $record, int|string $version): string
{
    $key = $record instanceof Model ? $record->getRouteKey() : $record;

    return EntityTag::of(is_scalar($key) ? (string) $key : '', $version);
}

/** @param TestResponse<Response> $response */
function pageOf(TestResponse $response): object
{
    preg_match('/<script data-page="app" type="application\/json">(.*?)<\/script>/s', (string) $response->getContent(), $found);
    $page = json_decode($found[1] ?? '', flags: JSON_THROW_ON_ERROR);
    assert(is_object($page));

    return $page;
}

/**
 * The page's props, which hold the contract.
 *
 * @param  TestResponse<Response>  $response
 */
function propsOf(TestResponse $response, string $definition): stdClass
{
    $page = pageOf($response->assertOk());
    assert(isset($page->props) && $page->props instanceof stdClass);
    $props = clone $page->props;
    unset($props->errors);
    expect(Contract::problems("contract/v1/pages.schema.json#/\$defs/{$definition}", $props))->toBe([]);

    return $page->props;
}

/** @return array<string, mixed> */
function wire(mixed $value): array
{
    /** @var array<string, mixed> */
    return json_decode((string) json_encode($value), true);
}

/** @return array<string, array<string, mixed>> */
function shownFields(mixed $components): array
{
    $fields = [];
    /** @var list<array{name?: string, children?: mixed}> $components */
    foreach ($components as $component) {
        $fields = [...$fields, ...(isset($component['name']) ? [$component['name'] => $component] : shownFields($component['children'] ?? []))];
    }

    return $fields;
}

/** @return array<string, array<string, mixed>> */
function filtersOf(mixed $filters): array
{
    /** @var array<string, array<string, mixed>> */
    return array_column((array) $filters, null, 'name');
}

/** @return list<mixed> */
function listed(string $url): array
{
    /** @var list<mixed> */
    return data_get(wire(propsOf(get($url), 'ResourcesIndexProps')), 'records.data.*.id');
}

/** @return array<string, mixed> */
function toasted(): array
{
    $toasts = Session::get('inertia.flash_data.toasts');
    expect($toasts)->toBeArray()->toHaveCount(1);
    Session::forget('inertia.flash_data');

    /** @var array<string, mixed> */
    return is_array($toasts) ? $toasts[0] : [];
}

/** The URL of the only action in the only toast. */
function offeredByToast(string $name, bool $stays = true): string
{
    $toast = toasted();
    expect(data_get($toast, 'duration'))->toBe($stays ? 'persistent' : null)->and(data_get($toast, 'actions.0.name'))->toBe($name)->and(data_get($toast, 'actions.0.close'))->toBeTrue();

    /** @var string */
    return data_get($toast, 'actions.0.runUrl');
}

function textOf(mixed $text): string
{
    return is_string($text) ? $text : '';
}

/** @return list<string> */
function keysOf(Post ...$posts): array
{
    return array_values(array_map(fn (Post $post): string => (string) $post->id, $posts));
}

/**
 * @param  list<\Halogen\Resource<*>>  $resources
 * @param  class-string<Publication>|null  $tenants
 */
function faults(array $resources, ?string $tenants = Publication::class): string
{
    try {
        app(Declarations::class)->check($resources, $tenants === null ? null : Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk')->tenant($tenants)->definition());
    } catch (InvalidDeclarations $invalid) {
        return $invalid->getMessage();
    }

    return '';
}

/** Holds the session as a save beside the request does. */
function holdSession(): void
{
    withCookie(config()->string('session.cookie'), $id = Str::random(40));
    // Laravel's JSON helpers send no cookie otherwise.
    withCredentials();
    Cache::lock("session:{$id}", 600)->get();
    Sleep::fake(syncWithCarbon: true);
}
