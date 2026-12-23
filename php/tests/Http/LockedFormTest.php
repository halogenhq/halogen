<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\NewsroomTestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(NewsroomTestCase::class);

const LOCKED_NOTICE = ['component' => 'Callout', 'heading' => 'It is in the archive.', 'status' => 'warning'];

it('shows the form of a locked record read-only under the reason, on its Edit page alone', function () {
    $forge = publication('forge');
    actingAs(editor($forge));
    $issue = Issue::query()->create(['publication_id' => $forge->id, 'title' => 'Archived']);
    $edit = wire(propsOf(get("/newsroom/forge/issues/{$issue->id}/edit"), 'ResourcesEditProps'));

    expect(data_get($edit, 'resource.form.locked'))->toBeTrue()
        ->and(data_get($edit, 'resource.form.components.0'))->toMatchArray(LOCKED_NOTICE)
        ->and(data_get($edit, 'resource.form.components.1.readOnly'))->toBeTrue()
        ->and(data_get($edit, 'record.title'))->toBe('Archived')
        ->and(data_get(wire(propsOf(get("/newsroom/forge/issues/{$issue->id}"), 'ResourcesViewProps')), 'resource.form.locked'))->toBeNull();
    $issue->update(['title' => 'Open']);
    expect(data_get(wire(propsOf(get("/newsroom/forge/issues/{$issue->id}/edit"), 'ResourcesEditProps')), 'resource.form.locked'))->toBeNull();
});

it('refuses a save, a live validation and a live field of a locked record before it reads the values', function () {
    $forge = publication('forge');
    actingAs(editor($forge));
    $issue = Issue::query()->create(['publication_id' => $forge->id, 'title' => 'Archived']);

    patchJson("/newsroom/forge/issues/{$issue->id}", ['title' => ''])->assertConflict()->assertJsonPath('message', 'It is in the archive.');
    patchJson("/newsroom/forge/issues/{$issue->id}", ['title' => ''], ['Precognition' => 'true'])->assertConflict();
    postJson('/newsroom/forge/issues/form-state', ['action' => 'update', 'key' => $issue->id, 'field' => 'title', 'state' => []])->assertConflict();
    expect($issue->refresh()->title)->toBe('Archived');
});

it('locks the modals that edit a record too', function () {
    $forge = publication('forge');
    actingAs($editor = editor($forge));
    $issue = Issue::query()->create(['publication_id' => $forge->id, 'title' => 'Archived']);
    $url = "/newsroom/forge/series/fields/issue_id/option-form/{$issue->id}";

    getJson($url)->assertOk()->assertJsonPath('form.locked', true)->assertJsonPath('form.components.0.heading', 'It is in the archive.');
    patchJson($url, ['title' => 'New'])->assertConflict();

    $editor->update(['role' => 'editor']);
    $tag = Tag::query()->create(['publication_id' => $forge->id, 'name' => 'Archived']);
    $list = wire(propsOf(get("/newsroom/forge/tags?edit={$tag->id}"), 'ResourcesIndexProps'));
    expect(data_get($list, 'recordModal.lockedForm.locked'))->toBeTrue()
        ->and(data_get($list, 'recordModal.lockedForm.components.0'))->toMatchArray(LOCKED_NOTICE);
});
