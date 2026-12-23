<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Testing\TestResponse;
use Inertia\Testing\AssertableInertia;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;

uses(NewsroomTestCase::class);

/** @return TestResponse<Response> */
function modal(string $url): TestResponse
{
    return get($url, ['X-Inertia' => 'true', 'X-Inertia-Version' => version('newsroom'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'recordModal']);
}

/** The Forge's tag, as an editor of The Forge alone sees it. */
function tag(string $role = 'editor'): Tag
{
    $forge = publication('forge');
    actingAs($editor = editor($forge));
    $editor->update(['role' => $role]);

    return Tag::query()->create(['publication_id' => $forge->id, 'name' => 'Rust']);
}

it('lists the records, and opens the View page alone of each', function () {
    $tag = tag();
    $props = wire(propsOf(get('/newsroom/forge/tags'), 'ResourcesIndexProps'));

    expect($props['simple'])->toBeTrue()->and(array_key_exists('recordModal', $props))->toBeFalse()
        ->and(data_get($props, "recordActions.{$tag->id}.edit.url"))->toBe("/newsroom/forge/tags?edit={$tag->id}")
        ->and(array_key_exists('simple', wire(propsOf(get('/newsroom/forge/issues'), 'ResourcesIndexProps'))))->toBeFalse();
    get("/newsroom/forge/tags/{$tag->id}")->assertOk()->assertInertia(fn (AssertableInertia $page): AssertableInertia => $page->component('Halogen/Resources/View', false)->where('record.name', 'Rust'));
    foreach (['create', "{$tag->id}/edit"] as $page) {
        get("/newsroom/forge/tags/{$page}")->assertNotFound();
    }
});

it('opens the modal that the URL names', function () {
    $tag = tag();
    $create = wire(propsOf(get('/newsroom/forge/tags?create=1'), 'ResourcesIndexProps'));
    $edit = wire(propsOf(get("/newsroom/forge/tags?edit={$tag->id}"), 'ResourcesIndexProps'));

    expect($create['recordModal'])->toBe(['downloadUrls' => [], 'fileUrls' => [], 'optionLabels' => []])
        ->and(data_get($edit, 'recordModal.record'))->toHaveKeys(['id', 'name', 'version'])
        ->and(data_get($edit, 'recordModal.record.name'))->toBe('Rust');
    modal("/newsroom/forge/tags?edit={$tag->id}")->assertOk()->assertJsonPath('props.recordModal.record.name', 'Rust')->assertJsonMissingPath('props.records');
});

it("opens no modal of another tenant's record", function () {
    tag();
    $other = Tag::query()->create(['publication_id' => publication('anvil')->id, 'name' => 'Go']);
    modal("/newsroom/forge/tags?edit={$other->id}")->assertNotFound()->assertDontSee('"Go"', escape: false);
});

it('opens no modal for a user whom the policy refuses', function () {
    $tag = tag('proofreader');
    modal('/newsroom/forge/tags?create=1')->assertForbidden();
    modal("/newsroom/forge/tags?edit={$tag->id}")->assertForbidden();
    from('/newsroom/forge/tags')->patchJson("/newsroom/forge/tags/{$tag->id}", ['name' => 'Taken'])->assertForbidden();
});

it('saves from the modal and goes back to the list as it was', function () {
    $tag = tag();
    $list = '/newsroom/forge/tags?page=1&per_page=25';
    from($list)->post('/newsroom/forge/tags', ['name' => 'Go'], ['X-Inertia' => 'true'])->assertStatus(302)->assertRedirect($list)
        ->assertInertiaFlash('toasts.0.title', 'Tag created')->assertInertiaFlash('toasts.0.body', 'Go')
        ->assertInertiaFlash('toasts.0.actions.0.url', '/newsroom/forge/tags/'.Tag::query()->where('name', 'Go')->sole()->id);
    expect(Tag::query()->where('name', 'Go')->sole()->publication_id)->toBe($tag->publication_id);

    $version = modal("/newsroom/forge/tags?edit={$tag->id}")->json('props.recordModal.record.version');
    $save = fn (string $name) => from($list)->patch("/newsroom/forge/tags/{$tag->id}", ['name' => $name, 'version' => $version], ['X-Inertia' => 'true']);
    $save('Rust language')->assertStatus(303)->assertRedirect($list)->assertSessionHas('inertia.flash_data.toasts.0.title', 'Tag saved');
    $save('Late')->assertStatus(303)->assertRedirect($list)->assertSessionHas('inertia.flash_data.conflict.theirs.name', 'Rust language');
    from($list)->post('/newsroom/forge/tags', ['name' => ''], ['X-Inertia' => 'true'])->assertRedirect($list)->assertSessionHasErrors('name');
    from($list)->post("/newsroom/forge/tags/{$tag->id}/actions/delete")->assertRedirect($list);
    expect(Tag::query()->pluck('name')->all())->toBe(['Go']);
});
