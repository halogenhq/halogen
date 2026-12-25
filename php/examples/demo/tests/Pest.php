<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Publication;
use App\Models\User;
use Halogen\Testing\PanelTester;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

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
