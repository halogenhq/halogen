<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TextEntry;
use Halogen\Form\Section;
use Halogen\Http\RecordEntries;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Tests\DeskTestCase;
use Halogen\Tests\Fixtures\Desk\DossierResource;
use Halogen\Tests\Fixtures\Desk\StoryResource;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Widgets\ListUrl;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use Inertia\Testing\AssertableInertia;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;

uses(DeskTestCase::class);

/** @return array<string, mixed> The component of the infolist that the names lead to. */
function shownIn(mixed $components, string $name): array
{
    foreach (is_array($components) ? $components : [] as $component) {
        assert(is_array($component));
        if (($component['name'] ?? $component['heading'] ?? null) === $name) {
            /** @var array<string, mixed> */
            return $component;
        }
        $inside = shownIn($component['children'] ?? [], $name);
        if ($inside !== []) {
            return $inside;
        }
    }

    return [];
}

it('sends the values of the entries that the user sees, and what names the record', function () {
    $post = dossier(['title' => 'Nightly', 'fee' => '80.00', 'settings' => [['url' => 'https://example.com', 'secret' => 'x']]]);
    actingAs(user('admin'));

    $page = get("/desk/dossiers/{$post->id}")->assertOk();
    expect((array) $page->inertiaProps('record'))->toMatchArray(['id' => $post->id, 'title' => 'Nightly', 'status' => 'draft', 'fee' => '80.00', 'margin' => 40, 'author__name' => $post->author?->name])
        ->toHaveKey('settings', [['values' => ['url' => 'https://example.com'], 'urls' => ['url' => 'https://example.com']]])
        ->and(array_keys((array) $page->inertiaProps('record')))->not->toContain('featured', 'comments', 'comments_count', '$version', 'published_at')
        ->and($page->inertiaProps('entryUrls'))->toBe(['status' => "/blog/{$post->id}"])
        ->and((array) $page->inertiaProps())->not->toHaveKeys(['optionLabels', 'fileUrls', 'lazyEntries']);
});

it('leaves out an entry that the policy or the record hides, with its value', function () {
    $post = dossier(['fee' => '80.00', 'author_id' => user('writer', 'writer@example.com')->id]);
    actingAs(user('editor'));

    foreach ([get("/desk/dossiers/{$post->id}")->inertiaProps(), getJson("/desk/dossiers/{$post->id}/record-view")->json()] as $view) {
        $components = data_get($view, 'resource.infolist.components');
        expect((array) data_get($view, 'record'))->not->toHaveKeys(['fee', 'margin', 'featured'])
            ->and(shownIn($components, 'fee'))->toBe([])
            ->and(shownIn($components, 'margin'))->toBe([])
            ->and(shownIn($components, 'featured'))->toBe([])
            ->and(shownIn($components, 'status'))->not->toBe([])
            ->and(json_encode($components))->not->toContain('"Group"');
    }
});

it('shows a callout while its condition holds on the record', function () {
    actingAs(user('admin'));
    $callouts = fn (Post $post): array => array_values(array_filter((array) get("/desk/dossiers/{$post->id}")->assertOk()->inertiaProps('resource.infolist.components'), fn (mixed $component): bool => data_get($component, 'component') === 'Callout'));

    expect($callouts(dossier()))->toBe([['component' => 'Callout', 'heading' => 'Nobody featured it']])
        ->and($callouts(dossier(['featured' => true])))->toBe([]);
});

it('shows the record actions of the entries and the sections with their states', function () {
    actingAs(user('admin'));
    $components = get('/desk/dossiers/'.dossier()->id)->inertiaProps('resource.infolist.components');
    $featured = get('/desk/dossiers/'.dossier(['featured' => true, 'status' => 'published'])->id);

    expect(data_get(shownIn($components, 'status'), 'suffixAction.action.name'))->toBe('publish')
        ->and(data_get(shownIn($components, 'status'), 'suffixAction.state'))->toBeArray()
        ->and(array_column((array) shownIn($components, 'Publishing')['headerActions'], 'action'))->toHaveCount(2)
        // A published post has no publish action, and the link has no URL.
        ->and(data_get(shownIn($featured->inertiaProps('resource.infolist.components'), 'Publishing'), 'headerActions', []))->toBe([])
        ->and($featured->inertiaProps('entryUrls'))->toBe([]);
});

it('names a lazy section by its key, whatever its heading says', function (Section $section) {
    $entry = TextEntry::computed('count', fn (): int => 1);
    Infolist::make([$section->schema([$entry])]);
    expect($entry->shown->lazy)->toBe('dates');
})->with([
    fn () => Section::make('Ngày và bình luận')->lazy()->key('dates'),
    fn () => Section::make('Ngày và bình luận')->key('dates')->lazy(),
]);

it('loads a lazy section once it is asked for, and with the record in a modal', function () {
    config(['inertia.testing.ensure_pages_exist' => false]);
    $post = dossier(comments: ['Good', 'Spam']);
    actingAs(user('admin'));

    $page = get("/desk/dossiers/{$post->id}")->assertInertia(fn (AssertableInertia $page) => $page->missing('lazyEntries')->reloadOnly('lazyEntries.discussion', fn (AssertableInertia $reload) => $reload
        ->where('lazyEntries.discussion.values.comments_count', 2)
        ->where('lazyEntries.discussion.values.comments.0.values', ['body' => 'Good', 'length' => 4])
        ->where('lazyEntries.discussion.values.comments.1.values', ['length' => 4])));
    getJson("/desk/dossiers/{$post->id}/record-view")->assertOk()->assertJsonPath('lazyEntries.discussion.values.comments_count', 2)->assertJsonMissingPath('record.comments_count');

    expect(shownIn($page->inertiaProps('resource.infolist.components'), 'Discussion'))->toHaveKey('lazy', 'discussion');
});

it('shows a column as the entry with HTML renders it, whichever entry shows it', function (bool $isFirst, bool $isLazy) {
    actingAs(user('admin'));
    app()->instance(PanelDefinition::class, app(Panels::class)->get('desk'));
    $post = dossier(['title' => '<p class="lead">Nightly</p>']);
    $resource = app(PanelResources::class)->get(DossierResource::class);
    $title = (new Columns(Post::class))->title;
    $html = TextEntry::make($title)->html();
    $plain = TextEntry::make($title)->limit(40);
    $source = $isLazy ? Section::make('Source')->lazy()->schema([$plain]) : $plain;
    $infolist = Infolist::make($isFirst ? [$html, $source] : [$source, $html]);
    $read = app(RecordEntries::class);

    expect($read->whole($resource, $infolist, $post)->values->entries['title'])->toBe('<p>Nightly</p>')
        ->and($read->peek($resource, $infolist, $post, ['title'])->states->values->entries['title'])->toBe('<p>Nightly</p>');
})->with([
    'HTML first' => [true, false],
    'plain first' => [false, false],
    'plain in a lazy section' => [true, true],
]);

it('gives an entry the color, the icon and the tooltip that its closures read from the record', function () {
    actingAs(user('admin'));
    app()->instance(PanelDefinition::class, app(Panels::class)->get('desk'));
    $post = dossier(['title' => 'Nightly', 'fee' => '80.00'], comments: ['Good', 'Spam']);
    $columns = new Columns(Post::class);
    $infolist = Infolist::make([
        TextEntry::make($columns->title)
            ->colorUsing(fn (Post $post): Color => Color::Danger)
            ->iconUsing(fn (Post $post): Icon => Icon::Pin)
            ->tooltipUsing(fn (Post $post): string => "Paid {$post->fee}"),
        TextEntry::make($columns->status)->tooltipUsing(fn (Post $post): ?string => null)->urlUsing(fn (Post $post): ListUrl => ListUrl::to(StoryResource::class)->tab('drafts')),
        RepeatableEntry::relationship($columns->comments)->schema(Comment::class, fn (Columns $comment): array => [
            TextEntry::make($comment->body)->iconUsing(fn (Comment $comment): ?Icon => $comment->body === 'Spam' ? Icon::Trash : null),
        ]),
    ]);
    $states = app(RecordEntries::class)->infolist(app(PanelResources::class)->get(DossierResource::class), $infolist, $post)->states;
    $sent = json_decode((string) json_encode($states), true);

    expect(data_get($sent, 'urls'))->toBe(['status' => 'http://localhost/desk/stories?tab=drafts'])
        ->and(data_get($sent, 'values.$entries'))->toBe(['title' => ['color' => 'danger', 'icon' => 'pin', 'tooltip' => 'Paid 80.00']])
        ->and(data_get($sent, 'values.comments.*.values'))->toBe([['body' => 'Good'], ['body' => 'Spam', '$entries' => ['body' => ['icon' => 'trash']]]])
        ->and(array_keys((array) data_get($sent, 'iconNodes')))->toEqualCanonicalizing(['pin', 'trash']);
});

it('refuses more items than the entry allows', function () {
    actingAs(user('admin'));

    getJson('/desk/dossiers/'.dossier(comments: ['One', 'Two', 'Three'])->id.'/record-view')->assertStatus(413);
});

it('reads a related record through its own resource', function () {
    $former = user('former', 'former@example.com');
    $post = dossier(['author_id' => $former->id]);

    actingAs(user('admin'));
    get("/desk/dossiers/{$post->id}")->assertInertia(fn (AssertableInertia $page) => $page->where('record.author__name', null));

    $post = dossier(['author_id' => user('writer', 'writer@example.com')->id]);
    get("/desk/dossiers/{$post->id}")->assertInertia(fn (AssertableInertia $page) => $page->whereNot('record.author__name', null));
    Session::flush();
    actingAs(user('freelancer', 'freelancer@example.com'));
    get("/desk/dossiers/{$post->id}")->assertInertia(fn (AssertableInertia $page) => $page->where('record.author__name', null));
});

it('shows a form its entries, and the entry of a hidden field to nobody', function () {
    $post = dossier(['fee' => '80.00', 'author_id' => user('writer', 'writer@example.com')->id]);

    actingAs(user('admin'));
    get("/desk/dossiers/{$post->id}/edit")->assertInertia(fn (AssertableInertia $page) => $page->where('record.status', 'draft')->where('record.fee', '80.00')->where('entryUrls', ['status' => "/desk/stories/{$post->id}"]));
    Session::flush();
    actingAs(user('editor', 'editor@example.com'));
    $props = get("/desk/dossiers/{$post->id}/edit")->assertOk()->inertiaProps();

    expect((array) data_get($props, 'record'))->toHaveKey('status')->and((array) data_get($props, 'record'))->not->toHaveKey('fee')
        ->and(data_get($props, 'resource.form.components.*.name'))->toBe(['title', 'status']);
});

it('shows the record in an action\'s modal, without what the user may not see', function () {
    $post = dossier(['title' => 'Nightly', 'fee' => '80.00', 'author_id' => user('writer', 'writer@example.com')->id]);
    $modal = fn (): TestResponse => getJson("/desk/dossiers/{$post->id}/action-modal?action=settle")->assertOk();

    actingAs(user('admin'));
    $schema = get('/desk/dossiers')->inertiaProps('resource.table.recordActions.1');
    expect(array_column((array) data_get($schema, 'modalContent.components'), 'name'))->toBe(['title', 'fee', 'featured'])
        ->and($modal()->json('content.values'))->toBe(['title' => 'Nightly', 'fee' => '80.00']);
    Session::flush();
    actingAs(user('editor', 'editor@example.com'));
    $schema = get('/desk/dossiers')->inertiaProps('resource.table.recordActions.1');
    expect(array_column((array) data_get($schema, 'modalContent.components'), 'name'))->toBe(['title', 'featured'])
        ->and($modal()->json('content.values'))->toBe(['title' => 'Nightly']);
});
