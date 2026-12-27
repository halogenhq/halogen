<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\TagResource;
use App\Enums\Role;
use App\Models\Tag;
use App\Models\User;
use Docs\Integrations\ProfilePage;
use Halogen\Navigation\NavigationBuilder;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Testing\HttpCases;
use Illuminate\Support\Facades\Gate;
use Tests\PayrollPage;
use Tests\ServesPanel;
use Tests\StocktakingPage;

$cases = HttpCases::read(__DIR__.'/../../../../conformance/http')->only('home');

it('answers each case of a panel without a dashboard as every language does', function (string $case) use ($cases) {
    config(['app.debug' => $cases->env($case)['APP_DEBUG'] === 'true']);
    $panel = match ($case) {
        'home/empty-panel' => Panel::make('empty')->profile(ProfilePage::class),
        'home/pages' => Panel::make('floor')->pages([StocktakingPage::class]),
        'home/sole-page-refused', 'home/sole-page-refused-without-debug' => Panel::make('office')->pages([PayrollPage::class]),
        'home/sole-resource-refused', 'home/sole-resource-refused-without-debug' => Panel::make('labels')->resources([TagResource::class]),
        'home/own-menu' => Panel::make('counter')->resources([CategoryResource::class, TagResource::class])
            ->navigationUsing(fn (NavigationBuilder $menu): NavigationBuilder => $menu->items([NavigationItem::for(CategoryResource::class)])),
        'home/login-refused', 'home/login-refused-without-debug' => Panel::make('safe'),
        default => Panel::make('catalog')->resources([CategoryResource::class, TagResource::class]),
    };
    Gate::define('open-payroll', fn (User $user): bool => $user->isAdmin());
    ServesPanel::serve($panel->renderer(React::class)->accessFor($panel->id === 'safe' ? 'open-payroll' : 'open-admin'));
    // The staff may create a category and a tag, and list the categories alone.
    Gate::before(fn (User $user, string $ability, array $arguments): ?bool => match (true) {
        $user->isAdmin() => null,
        [$ability, $arguments[0] ?? null] === ['viewAny', Tag::class] => false,
        $ability === 'create' => true,
        default => null,
    });

    $cases->run($case, app(), fn (string $role): User => member(Role::from($role)));
})->with($cases->names());
