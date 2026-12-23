<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\User;
use Tests\ServesPanel;
use Tests\TestCase;

// A streamed export limits the time of its process, which runs the rest of the suite too.
pest()->extend(TestCase::class)->afterEach(fn () => set_time_limit(0))->in('.');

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
