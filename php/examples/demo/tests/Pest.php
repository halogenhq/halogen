<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Meetup;
use App\Models\Publication;
use App\Models\User;
use Halogen\Testing\PanelTester;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

pest()->extend(TestCase::class)->in('.');

function persona(Role $role): User
{
    return User::query()->where('role', $role)->oldest('id')->firstOrFail();
}

function actAs(Role $role): User
{
    $user = User::query()->where('role', $role)->oldest('id')->firstOrFail();
    actingAs($user->forceFill(['locale' => 'en']));

    return $user;
}

function magazine(): Publication
{
    return Publication::query()->where('slug', 'forge')->firstOrFail();
}

function forge(TestCase $test): PanelTester
{
    return $test->panel(tenant: Publication::query()->where('slug', 'forge')->firstOrFail());
}

/**
 * What the edit page at the path sends as it saves, with the changes.
 *
 * @param  array<string, mixed>  $changes
 * @return array<string, mixed>
 */
function formOf(string $path, array $changes = []): array
{
    /** @var array<string, mixed> $record */
    $record = get("{$path}/edit")->assertOk()->inertiaProps('record');

    return [...$record, ...$changes];
}

/** What a list's lazy columns load after it, by record. */
function lazyStates(string $path): mixed
{
    $version = get($path)->assertOk()->inertiaPage()['version'] ?? null;

    return get($path, ['X-Inertia' => 'true', 'X-Inertia-Version' => is_string($version) ? $version : '', 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'lazyStates'])->assertOk()->json('props.lazyStates');
}

/** @return array<string, mixed> */
function meetupForm(Meetup $meetup): array
{
    return [
        'title' => $meetup->title,
        'starts_at' => $meetup->starts_at->toIso8601ZuluString(),
        'ends_at' => $meetup->ends_at?->toIso8601ZuluString(),
        'capacity' => $meetup->capacity,
        'reserved_seats' => $meetup->reserved_seats,
    ];
}
