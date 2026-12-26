<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\TagResource;
use App\Enums\Role;
use App\Models\Tag;
use App\Models\User;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Testing\HttpCases;
use Illuminate\Support\Facades\Gate;
use Tests\ServesPanel;
use Tests\StocktakingPage;

$cases = HttpCases::read(__DIR__.'/../../../../conformance/http')->only('home');

it('answers each case of a panel without a dashboard as every language does', function (string $case) use ($cases) {
    config(['app.debug' => $cases->env($case)['APP_DEBUG'] === 'true']);
    $panel = match ($case) {
        'home/empty-panel' => Panel::make('empty')->profile(StocktakingPage::class),
        'home/pages' => Panel::make('floor')->pages([StocktakingPage::class]),
        default => Panel::make('catalog')->resources([CategoryResource::class, TagResource::class]),
    };
    ServesPanel::serve($panel->renderer(React::class)->accessFor('open-admin'));
    Gate::before(fn (User $user, string $ability, array $arguments): ?bool => $ability === 'viewAny' && ($arguments[0] ?? null) === Tag::class && $user->role !== Role::Admin ? false : null);

    $cases->run($case, app(), fn (string $role): User => member(Role::from($role)));
})->with($cases->names());
