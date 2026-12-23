<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\getJson;

uses(NewsroomTestCase::class);

/**
 * @param  array<string, mixed>  $input
 * @return TestResponse<Response>
 */
function runIn(string $path, array $input = []): TestResponse
{
    return from('/newsroom/forge/articles')->post("/newsroom/forge/{$path}", $input, ['X-Inertia' => 'true', 'X-Inertia-Version' => version('newsroom')]);
}

it("runs an action on the open tenant's records alone", function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge, $anvil));
    [[$own], $spring] = written('articles', $forge, $editor);
    [[$their], $theirs] = written('articles', $anvil, $editor);
    $autumn = issue($forge, 'Autumn');
    $issues = fn (): array => Article::query()->whereKey([$own, $their])->orderBy('id')->pluck('issue_id', 'id')->all();

    foreach (['move', 'edit', 'delete', 'replicate'] as $action) {
        runIn("articles/{$their}/actions/{$action}", ['issue_id' => $autumn->id])->assertNotFound();
    }
    getJson("/newsroom/forge/articles/{$their}/action-modal?action=move")->assertNotFound();
    getJson("/newsroom/forge/articles/{$their}/actions/move/fields/issue_id/options")->assertNotFound();
    getJson("/newsroom/forge/articles/{$own}/actions/move/fields/issue_id/options")->assertOk()
        ->assertExactJson([['label' => 'Autumn', 'value' => (string) $autumn->id], ['label' => 'Spring', 'value' => (string) $spring->id]]);

    runIn("articles/{$own}/actions/move", ['issue_id' => $theirs->id])->assertSessionHasErrors(['issue_id']);
    // What the action writes itself can't give the record away either.
    runIn("articles/{$own}/actions/move", ['number' => $theirs->id])->assertForbidden();
    expect($issues())->toBe([$own => $spring->id, $their => $theirs->id]);
    runIn("articles/{$own}/actions/move", ['issue_id' => $autumn->id])->assertStatus(302);
    expect($issues())->toBe([$own => $autumn->id, $their => $theirs->id]);
});

it("runs a bulk action on the open tenant's records alone", function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge, $anvil));
    [$own, $spring] = written('articles', $forge, $editor);
    [$their, $theirs] = written('articles', $anvil, $editor);
    $autumn = issue($forge, 'Autumn');
    $in = fn (int $issue): array => Article::query()->where('issue_id', $issue)->orderBy('id')->pluck('id')->all();

    runIn('articles/bulk-actions/move-selected', ['keys' => [(string) $their[0], (string) $own[0]], 'input' => ['issue_id' => $autumn->id]])->assertStatus(302);
    expect(toasted()['title'])->toBe('Move selected: done for 1, skipped 1.')->and($in($autumn->id))->toBe([$own[0]])->and($in($theirs->id))->toBe($their);
    runIn('articles/bulk-actions/move-selected', ['all' => true, 'input' => ['number' => $theirs->id]]);
    expect(toasted()['title'])->toBe('Move selected: done for 0, skipped 2.')->and($in($theirs->id))->toBe($their)->and($in($spring->id))->toBe([$own[1]]);
});

it('gives a copy to the open tenant', function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge, $anvil));
    [[$own], $spring] = written('articles', $forge, $editor);

    runIn("articles/{$own}/actions/replicate")->assertRedirect();
    expect(Article::query()->where('title', 'Copy of Rust one')->sole()->issue_id)->toBe($spring->id);
    // The title is unique among the tenant's.
    runIn("articles/{$own}/actions/replicate")->assertSessionHasErrors(['title']);
});

it('runs the actions of a simple resource from its list', function () {
    $tag = tag();

    runIn("tags/{$tag->id}/actions/edit")->assertRedirect("/newsroom/forge/tags?edit={$tag->id}");
    runIn("tags/{$tag->id}/actions/replicate")->assertSessionHasErrors(['name']);
    getJson("/newsroom/forge/tags/{$tag->id}/record-view")->assertOk()->assertJsonPath('record.name', 'Rust');
    runIn("tags/{$tag->id}/actions/delete")->assertRedirect('/newsroom/forge/tags');
    expect(Tag::query()->count())->toBe(0);
});
