<?php

declare(strict_types=1);

use App\Models\User;
use Illuminate\Support\Sleep;
use Tests\ForgeCases;
use Tests\OctaneWorker;

it('answers each case as every language does', function (string $case) {
    Sleep::fake();
    ForgeCases::read()->run($case, app(), fn (string $role): User => User::query()->where('role', $role)->oldest('id')->firstOrFail(),
        serve: getenv('FORGE_OCTANE') === '1' ? (new OctaneWorker(app()))->serve(...) : null);
})->with(ForgeCases::read()->names());
