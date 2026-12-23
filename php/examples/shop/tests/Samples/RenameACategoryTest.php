<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/4
use App\Admin\CategoryResource;
use App\Enums\Role;
use App\Models\Category;
use App\Models\User;
use Halogen\Schema\Status;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('renames a category in the list', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $category = Category::query()->firstOrFail();
    $categories = $this->panel()->resource(CategoryResource::class);

    $categories->edit($category)->assertProp('recordModal.record.name', $category->name);

    $categories->update($category, ['name' => 'Studio sound', 'slug' => 'studio-sound'])
        ->assertNotified(Status::Success, 'Category saved');
    expect($category->refresh()->slug)->toBe('studio-sound');
});
// #endregion test-and-deploy/test-resources/4
