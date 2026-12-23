<?php

declare(strict_types=1);

// #region tables/reordering/test
use App\Admin\CategoryResource;
use App\Enums\Role;
use App\Models\Category;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('moves the second category up', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $categories = array_values(Category::query()->orderBy('position')->get()->all());
    $second = array_splice($categories, 1, 1)[0];

    $this->panel()->resource(CategoryResource::class)->reorder([$second, ...$categories])->assertSaved();

    expect($second->refresh()->position)->toBe(1);
});
// #endregion tables/reordering/test

beforeEach(fn () => app()->bind(CategoryResource::class, 'Docs\Tables\Reordering\CategoryResource'));
