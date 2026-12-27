<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Meetup;
use Spatie\Tags\Tag;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;

function topic(string $english): Tag
{
    return Tag::query()->where('name->en', $english)->where('type', 'topic')->sole();
}

it('brings what the Tags plugin boots with', function () {
    TestCase::assertPluginConforms('tags');
});

it('keeps the topics on a page of the editors, with how many meetups carry each', function () {
    actAs(Role::Editor);
    $rust = topic('Rust');

    expect(data_get(lazyStates('/admin/forge/topics'), "{$rust->id}.records"))->toBe(Meetup::query()->withAnyTags([$rust])->count());
    foreach ([Role::Moderator, Role::Author, Role::Viewer] as $role) {
        actingAs(persona($role));
        get('/admin/forge/topics')->assertForbidden();
    }
});

it('lets the community team choose among the topics, and an editor name one', function () {
    $meetup = Meetup::query()->oldest('id')->firstOrFail();
    actAs(Role::Moderator);

    patch("/admin/forge/meetups/{$meetup->id}", [...meetupForm($meetup), 'topics' => ['Rust']])->assertSessionHasNoErrors();
    patch("/admin/forge/meetups/{$meetup->id}", [...meetupForm($meetup), 'topics' => ['Tokio']])->assertSessionHasErrors('topics.0');
    expect($meetup->tagsWithType('topic')->pluck('name')->all())->toBe(['Rust']);
    actAs(Role::Editor);
    patch("/admin/forge/meetups/{$meetup->id}", [...meetupForm($meetup), 'topics' => ['Rust', 'Tokio']])->assertSessionHasNoErrors();
    expect($meetup->load('tags')->tagsWithType('topic')->pluck('name')->all())->toBe(['Rust', 'Tokio']);
});

it('finds the meetups of a topic', function () {
    actAs(Role::Moderator);
    $react = topic('Accessibility');
    $of = Meetup::query()->withAnyTags([$react])->sole();
    $path = "/admin/forge/meetups?filter[topics][]={$react->id}&filter[upcoming]=0";

    expect(data_get(get($path)->assertOk()->inertiaProps('records'), 'data.*.id'))->toBe([$of->id])
        ->and(data_get(lazyStates($path), "{$of->id}.topic_names"))->toBe(['Frontend', 'Accessibility']);
});
