<?php

declare(strict_types=1);

use App\Models\User;
use Halogen\Testing\HttpCases;

// The Forge runs the other areas.
$cases = HttpCases::read(__DIR__.'/../../../../conformance/http')->only('smoke', 'samples')->knownMissing(__DIR__.'/known-missing.json');

it('answers each case as every language does', function (string $case) use ($cases) {
    $cases->run($case, app(), fn (string $role): User => User::query()->where('role', $role)->oldest('id')->firstOrFail());
})->with($cases->names());
