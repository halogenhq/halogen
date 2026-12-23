<?php

declare(strict_types=1);

use App\Admin\IssueResource;
use App\Admin\PostResource;
use App\Admin\SubscriberResource;
use App\Enums\Role;
use App\Models\Issue;
use App\Models\Post;
use App\Models\Publication;
use App\Models\Subscriber;
use Illuminate\Database\Eloquent\Model;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;
use function Pest\Laravel\patchJson;

it('launches a title and leads its admin there', function () {
    $admin = persona(Role::Admin);
    actingAs($admin);

    foreach (['forge' => 'The slug has already been taken.', 'New' => 'The panel uses this address for a page of its own.', 'login' => 'The panel uses this address for a page of its own.'] as $slug => $message) {
    }
    patch('/admin/new', ['name' => 'Bellows', 'slug' => 'bellows', 'tagline' => 'Air for the fire'])->assertRedirect('/admin/bellows');
    expect(Publication::query()->where('slug', 'bellows')->sole()->users()->pluck('users.id')->all())->toBe([$admin->id]);
    expect(get('/admin/bellows/posts')->assertOk()->inertiaProps('records.total'))->toBe(0);

    actingAs(persona(Role::Editor));
    get('/admin/new')->assertForbidden();
    patchJson('/admin/new', ['name' => 'Tongs', 'slug' => 'tongs'])->assertForbidden();
    get('/admin/bellows/posts')->assertNotFound();
});

it('edits the profile of the open title alone', function () {
    actingAs(persona(Role::Admin));
    $other = Publication::query()->where('slug', '!=', 'forge')->firstOrFail();
    $name = $other->name;

    patchJson('/admin/forge/publication', ['name' => 'The Forge Weekly', 'color' => '#c9f31d'])->assertValid();
    expect(Publication::query()->where('slug', 'forge')->sole()->only('name', 'color'))->toBe(['name' => 'The Forge Weekly', 'color' => '#c9f31d'])
        ->and($other->refresh()->name)->toBe($name);

    actingAs(persona(Role::Editor));
    get('/admin/forge/publication')->assertForbidden();
});

it('keeps the language that a writer chooses for the portal', function () {
    $writer = persona(Role::Contributor);
    actingAs($writer);
    from('/write/forge/drafts')->put('/write/locale', ['locale' => 'en'])->assertRedirect('/write/forge/drafts');

    expect($writer->refresh()->only('portal_locale', 'locale'))->toBe(['portal_locale' => 'en', 'locale' => 'vi'])
        ->and(get('/write/forge/drafts')->inertiaProps('panel.locale'))->toBe('en');
});

it('shows a title nothing of another', function (string $resource, string $model) {
    /** @var TestCase $this */
    /** @var class-string<\Halogen\Resource<*>> $resource */
    /** @var class-string<Model> $model */
    $forge = Publication::query()->where('slug', 'forge')->sole();
    $theirs = $model::query()->whereRelation('publication', 'slug', '!=', 'forge')->firstOrFail();
    actingAs(persona(Role::Admin));

    $this->panel('admin', $forge)->resource($resource)->assertTenantIsolation($theirs);
})->with([
    'posts' => [PostResource::class, Post::class],
    'issues' => [IssueResource::class, Issue::class],
    'subscribers' => [SubscriberResource::class, Subscriber::class],
]);

it('lets browsers keep no copy of a logged-in user\'s pages', function () {
    expect(get('/admin/login')->headers->get('Cache-Control'))->toContain('no-cache');
    actingAs(persona(Role::Contributor));
    expect(get('/write/forge/drafts')->headers->get('Cache-Control'))->toContain('no-store');
});
