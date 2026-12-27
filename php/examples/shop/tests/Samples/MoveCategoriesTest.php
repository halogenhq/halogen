<?php

declare(strict_types=1);

// #region tables/tree/test
use App\Admin\CategoryResource;
use App\Enums\Role;
use App\Models\Category;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('moves coffee before headphones', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $named = fn (string $name): Category => Category::query()->where('name', $name)->firstOrFail();
    $coffee = $named('Coffee');

    $this->panel()->resource(CategoryResource::class)
        ->move($coffee, under: $named('Audio'), before: $named('Headphones'))
        ->assertSaved();

    expect($coffee->refresh()->parent_id)->toBe($named('Audio')->id)
        ->and($coffee->position)->toBe(1);
});
// #endregion tables/tree/test

beforeEach(fn () => app()->bind(CategoryResource::class, 'Docs\Tables\Tree\MenuCategoryResource'));
