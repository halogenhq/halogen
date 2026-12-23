<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\NewsroomTestCase;
use Halogen\Widgets\Context;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

uses(NewsroomTestCase::class);

it("adds up the tenant's records alone, whatever the widget's conditions, and caches them by tenant", function () {
    config(['cache.default' => 'array']);
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    foreach ([[$forge, 'Rust', 'First'], [$forge, 'Go', 'First'], [$forge, 'PHP', 'First'], [$anvil, 'Rust', 'Second']] as [$publication, $title, $issue]) {
        $held = Issue::query()->firstOrCreate(['publication_id' => $publication->id, 'title' => $issue]);
        Article::query()->create(['title' => $title, 'issue_id' => $held->id, 'author_id' => $editor->id]);
    }
    actingAs($editor);
    $figures = fn (string $tenant): mixed => data_get(wire(propsOf(get("/newsroom/{$tenant}/articles"), 'ResourcesIndexProps')), 'widget:article-figures.stats.*.value');

    expect($figures('forge'))->toBe([3, 2])->and($figures('anvil'))->toBe([1, 1])->and($figures('forge'))->toBe([3, 2]);
    Session::flush();
});

it('refuses to add up what no resource gives a tenant', function () {
    $forge = publication('forge');
    actingAs(editor($forge));
    get('/newsroom/forge/articles')->assertOk();

    expect(fn () => (new Context)->scope(Post::query()))->toThrow(LogicException::class, 'belongs to the tenant');
});
