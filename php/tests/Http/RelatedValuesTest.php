<?php

declare(strict_types=1);

use Halogen\Api\Api;
use Halogen\Declarations;
use Halogen\Eloquent\Columns;
use Halogen\Events\RecordUpdated;
use Halogen\Form\CheckboxList;
use Halogen\Form\CustomField;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\InvalidDeclarations;
use Halogen\Panel;
use Halogen\PanelChecks;
use Halogen\PanelResources;
use Halogen\RelatedValues\FileRules;
use Halogen\RelatedValues\Upload;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Gazette\Extra;
use Halogen\Tests\Fixtures\Gazette\GazetteArticleResource;
use Halogen\Tests\Fixtures\Gazette\GazetteIssueResource;
use Halogen\Tests\Fixtures\Gazette\Photos;
use Halogen\Tests\Fixtures\Gazette\Quota;
use Halogen\Tests\Fixtures\Gazette\Slots;
use Halogen\Tests\Fixtures\Gazette\Stickers;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\StaffResource;
use Halogen\Tests\GazetteTestCase;
use Halogen\Tests\WireTestCase;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(GazetteTestCase::class);

const GAZETTE = '/gazette/forge/articles';

/** @return array{Publication, Editor, Article} */
function gazette(string $role = 'chief', string $slug = 'forge'): array
{
    $publication = Publication::query()->where('slug', $slug)->first() ?? publication($slug);
    $editor = editor($publication);
    $editor->forceFill(['role' => $role])->save();
    switchTo($editor);
    $article = Article::query()->create(['title' => ucfirst($slug), 'issue_id' => issue($publication, 'June')->id, 'author_id' => $editor->id]);

    return [$publication, $editor, $article];
}

/** @return array<string, mixed> */
function page(Article $article): array
{
    return wire(propsOf(get(GAZETTE."/{$article->id}/edit"), 'ResourcesEditProps'));
}

/**
 * @param  array<string, mixed>  $values
 * @return TestResponse<Response>
 */
function change(Article $article, array $values, string $version = '*'): TestResponse
{
    return from(GAZETTE."/{$article->id}/edit")->patch(GAZETTE."/{$article->id}", [...$article->only('title', 'issue_id', 'author_id'), ...$values], ['If-Match' => $version]);
}

/** @return list<string> */
function extras(Article $article, string $kind): array
{
    return Extra::of($article->newCollection([$article]), $kind)[$article->id] ?? [];
}

function photo(string $name = 'harbour.png', ?string $contents = null, string $field = 'photos'): string
{
    $token = post('/gazette/forge/uploads?resource=articles&field='.$field, ['file' => sent($contents ?? png(), $name)], ['Accept' => 'application/json'])->assertOk()->json('token');

    return is_string($token) ? $token : '';
}

it('saves each value with a new record', function () {
    [, $editor, $article] = gazette();
    $create = wire(propsOf(get(GAZETTE.'/create'), 'ResourcesCreateProps'));
    expect(data_get($create, 'resource.form.components.4'))->toMatchArray(['name' => 'slots', 'default' => [], 'recordOptions' => true])
        ->and(data_get($create, 'resource.form.components.6.upload'))->toBe(['image' => true, 'maxSize' => 1]);

    post(GAZETTE, ['title' => 'Bridges', 'issue_id' => $article->issue_id, 'author_id' => $editor->id, 'stickers' => ['star'], 'slots' => ['front'], 'quota' => '40', 'photos' => []])->assertSessionHasNoErrors()->assertRedirect();
    $created = Article::query()->where('title', 'Bridges')->sole();
    expect([extras($created, 'sticker'), extras($created, 'slot'), extras($created, 'quota')])->toBe([['star'], ['front'], ['40']])
        ->and(data_get(page($created), 'record'))->toMatchArray(['stickers' => ['star'], 'slots' => ['front'], 'quota' => 40]);
});

it('shows the values in a list, which one call loads, and on the View page', function () {
    [$publication, , $article] = gazette();
    $second = $article->replicate()->fill(['title' => 'Second']);
    $second->save();
    Extra::put($article, 'quota', ['12']);
    Extra::put($second, 'sticker', ['star']);
    expect(array_column((array) get(GAZETTE)->assertOk()->inertiaProps('records.data'), 'stickers', 'title'))->toEqual(['Forge' => null, 'Second' => ['star']])->and(Stickers::$loads)->toBe(1);
    $states = fn (): mixed => get(GAZETTE, ['X-Inertia' => 'true', 'X-Inertia-Version' => version('gazette'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'lazyStates'])->assertOk()->json('props.lazyStates');
    expect($states())->toEqual([$article->id => ['quota' => 12], $second->id => ['quota' => null]])
        ->and(wire(get(GAZETTE."/{$article->id}")->assertOk()->inertiaProps('record')))->toMatchArray(['quota' => 12, 'stickers' => null]);

    switchTo(editor($publication));
    expect($states())->toBeNull()->and(wire(get(GAZETTE."/{$article->id}")->assertOk()->inertiaProps('record')))->not->toHaveKey('quota');
});

it("refuses what the field's rules and its class refuse, each item at its place", function () {
    [, , $article] = gazette();
    change($article, ['stickers' => ['star', 'burnt']])->assertSessionHasErrors(['stickers.1' => 'It burnt.']);
    change($article, ['stickers' => ['a', 'b', 'c', 'd']])->assertSessionHasErrors('stickers');
    change($article, ['stickers' => 'star', 'quota' => 0])->assertSessionHasErrors(['stickers', 'quota']);
    change($article, ['quota' => 'many'])->assertSessionHasErrors('quota');
    patchJson(GAZETTE."/{$article->id}", ['stickers' => ['burnt']], ['Precognition' => 'true', 'Precognition-Validate-Only' => 'stickers'])
        ->assertUnprocessable()->assertJsonPath('errors.stickers\.0', null)->assertJsonFragment(['stickers.0' => ['It burnt.']]);
    expect(Extra::query()->count())->toBe(0);
});

it('leaves a value alone that the form sends nothing of, that is locked or that the user has no sight of', function () {
    [$publication, , $article] = gazette();
    Extra::put($article, 'sticker', ['star']);
    Extra::put($article, 'quota', ['12']);
    change($article, ['title' => 'Sealed'])->assertSessionHasNoErrors();
    expect([extras($article, 'sticker'), extras($article, 'quota')])->toBe([['star'], ['12']]);
    change($article->refresh(), ['quota' => 90])->assertSessionHasNoErrors();
    expect(extras($article, 'quota'))->toBe(['12']);

    $article->update(['title' => 'Open']);
    $editor = editor($publication);
    switchTo($editor);
    $props = page($article);
    expect((array) data_get($props, 'record'))->not->toHaveKey('quota')->and(json_encode(data_get($props, 'resource.form')))->not->toContain('quota');
    change($article, ['quota' => 90]);
    expect(extras($article, 'quota'))->toBe(['12']);
});

it('refuses a save over what another user saved, whose values it shows', function () {
    Event::fake([RecordUpdated::class]);
    [, , $article] = gazette();
    Extra::put($article, 'sticker', ['star', 'moon']);
    $version = data_get(page($article), 'record.$version');
    assert(is_string($version));

    // The same stickers in another order are the same version.
    Extra::put($article, 'sticker', ['moon', 'star']);
    change($article, ['stickers' => ['moon']], $version)->assertSessionHasNoErrors()->assertSessionMissing('inertia.flash_data.conflict');
    expect(extras($article, 'sticker'))->toBe(['moon']);
    Event::assertDispatched(fn (RecordUpdated $event): bool => $event->changes === ['stickers' => ['moon']]);

    change($article, ['stickers' => ['7']], $version)->assertRedirect()->assertSessionHas('inertia.flash_data.conflict.theirs.stickers', ['moon']);
    expect(extras($article, 'sticker'))->toBe(['moon']);
});

it('logs what a save changed, for those who see the field', function () {
    [$publication, , $article] = gazette();
    change($article, ['quota' => 40, 'stickers' => ['star'], 'slots' => []])->assertSessionHasNoErrors();
    $changes = fn (): array => array_column((array) data_get(wire(get(GAZETTE."/{$article->id}", ['X-Inertia' => 'true', 'X-Inertia-Version' => version('gazette'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/View', 'X-Inertia-Partial-Data' => 'activity'])->assertOk()->json()), 'props.activity.data.0.changes'), null, 'field');
    expect(array_keys($changes()))->toEqualCanonicalizing(['stickers', 'quota'])->and($changes()['quota'])->toMatchArray(['old' => null, 'new' => 40]);

    switchTo(editor($publication));
    expect(array_keys($changes()))->toBe(['stickers']);
});

it('copies what the class copies, of the fields that the copy takes', function () {
    [, , $article] = gazette();
    Extra::put($article, 'sticker', ['star']);
    Extra::put($article, 'slot', ['left']);
    Extra::put($article, 'quota', ['12']);
    postJson(GAZETTE."/{$article->id}/actions/replicate")->assertRedirect();
    $copy = Article::query()->latest('id')->firstOrFail();
    expect($copy->id)->not->toBe($article->id)
        ->and([extras($copy, 'sticker'), extras($copy, 'slot'), extras($copy, 'quota')])->toBe([['star'], [], []]);
});

it("finds a class's options for those who write the field", function () {
    [$publication, $editor] = gazette();
    $url = GAZETTE.'/fields/stickers/options';
    getJson("{$url}?search=o")->assertOk()->assertExactJson([['label' => 'Moon', 'value' => 'moon']]);
    getJson("{$url}?search=star")->assertOk()->assertExactJson([['label' => 'Star', 'value' => 'star', 'description' => 'Of gold.', 'image' => '/star.svg', 'props' => ['points' => 5]]]);
    getJson("{$url}?values[]=7&values[]=none")->assertOk()->assertExactJson([['label' => 'Seven', 'value' => '7']]);
    getJson(GAZETTE.'/fields/quota/options')->assertNotFound();
    getJson(GAZETTE.'/fields/photos/options')->assertNotFound();
    $editor->update(['role' => 'stringer']);
    switchTo($editor);
    getJson(GAZETTE.'/fields/stickers/options')->assertOk();
    switchTo(editor(publication('anvil')));
    getJson("{$url}?search=o")->assertNotFound();
    $publication->users()->attach($reader = editor());
    $reader->update(['role' => 'reader']);
    switchTo($reader);
    getJson("{$url}?search=o")->assertForbidden();
});

it('offers a list of its own for each record and user', function () {
    [$publication, , $article] = gazette('editor');
    [, , $foreign] = gazette('editor', 'anvil');
    switchTo($writer = editor($publication));
    $url = GAZETTE.'/fields/slots/options';
    getJson("{$url}?record={$article->id}")->assertOk()->assertExactJson([
        'disabledOptions' => ['front'],
        'options' => [['label' => 'Front page', 'value' => 'front', 'description' => 'The chief gives it.']],
        'optionGroups' => [['label' => 'Inside', 'options' => [['label' => 'Left', 'value' => 'left'], ['label' => 'Right of Forge', 'value' => 'right']]]],
    ]);
    getJson("{$url}?record={$foreign->id}")->assertNotFound();
    getJson($url)->assertOk()->assertJsonPath('optionGroups.0.options.1.label', 'Right');

    change($article, ['slots' => ['front']])->assertSessionHasErrors('slots');
    change($article, ['slots' => ['nowhere']])->assertSessionHasErrors('slots');
    Extra::put($article, 'slot', ['front', 'gone']);
    change($article, ['slots' => ['front', 'gone', 'left']])->assertSessionHasNoErrors();
    expect(extras($article, 'slot'))->toBe(['front', 'gone', 'left']);
    $writer->update(['role' => 'chief']);
    switchTo($writer);
    getJson($url)->assertOk()->assertJsonMissingPath('disabledOptions');
});

it('takes a tag that nobody suggested from those who may add one alone', function () {
    [$publication, , $article] = gazette();
    $field = fn (): mixed => array_last((array) data_get(page($article), 'resource.form.components'));
    expect($field())->toMatchArray(['suggestions' => ['Harbour'], 'searchResults' => true, 'searchDebounce' => 500, 'emptyMessage' => 'No keyword matches.'])
        ->and((array) $field())->not->toHaveKey('withoutNewTags');
    change($article, ['keywords' => ['Tides', 'Bridges']])->assertSessionHasNoErrors();
    expect(extras($article, 'keyword'))->toBe(['Tides', 'Bridges']);

    switchTo(editor($publication));
    expect($field())->toMatchArray(['withoutNewTags' => true]);
    getJson(GAZETTE.'/fields/keywords/options?search=b')->assertOk()->assertJsonPath('*.value', ['Bridges', 'Boats']);
    change($article, ['keywords' => ['Tides', 'Harbour', 'Boats']])->assertSessionHasNoErrors();
    change($article, ['keywords' => ['Tides', 'boats', 'Storms']])->assertSessionHasErrors(['keywords.1' => 'The selected keywords is invalid.', 'keywords.2']);
    expect(extras($article, 'keyword'))->toBe(['Tides', 'Harbour', 'Boats']);
});

describe('a file that a component uploads', function () {
    it('goes to the class as the record saves', function () {
        [, , $article] = gazette();
        $token = photo();
        expect(Storage::disk('local')->allFiles())->not->toBe([]);
        change($article, ['photos' => [$token]])->assertSessionHasNoErrors();
        expect(extras($article, 'photo'))->toBe(['harbour.png'])->and(Storage::disk('public')->allFiles())->toBe(['photos/harbour.png'])
            ->and(Storage::disk('local')->allFiles())->toBe([]);

        change($article, ['photos' => ['harbour.png']])->assertSessionHasNoErrors();
        change($article, ['photos' => ['harbour.png', $token]])->assertSessionHasErrors(['photos.1' => 'This is no photo.']);
    });

    it('is of the field, the user and the tenant that uploaded it', function () {
        [$publication, , $article] = gazette();
        $upload = fn (string $field, UploadedFile $file, string $tenant = 'forge') => post("/gazette/{$tenant}/uploads?resource=articles&field={$field}", ['file' => $file], ['Accept' => 'application/json']);
        $upload('photos', sent(png().str_repeat('x', 2048)))->assertUnprocessable();
        $upload('photos', sent('<svg xmlns="http://www.w3.org/2000/svg"/>', 'a.svg', 'image/svg+xml'))->assertUnprocessable();
        $upload('stickers', sent(png()))->assertNotFound();
        $upload('photos', sent(png()), 'anvil')->assertNotFound();
        $token = photo();
        change($article, ['stickers' => [$token], 'photos' => ['a-token']])->assertSessionHasErrors('photos.0');
        switchTo(editor($publication));
        change($article, ['photos' => [$token]])->assertSessionHasErrors('photos.0');
    });

    it('stays for the next try where the save fails, whose files go', function () {
        [, , $article] = gazette();
        $token = photo();
        Photos::$fails = true;
        change($article, ['title' => 'Darker', 'photos' => [$token]])->assertSessionHasErrors(['photos' => 'The darkroom is dark.']);
        expect(Storage::disk('public')->allFiles())->toBe([])->and($article->refresh()->title)->toBe('Forge')->and(extras($article, 'photo'))->toBe([]);

        Photos::$fails = false;
        change($article, ['photos' => [$token]])->assertSessionHasNoErrors();
        expect(extras($article, 'photo'))->toBe(['harbour.png']);
    });

    it('goes to the action whose modal uploaded it', function () {
        [, , $article] = gazette();
        $url = GAZETTE."/{$article->id}";
        $token = post("/gazette/forge/uploads?resource=articles&record={$article->id}&action=file-print&field=print", ['file' => sent(png(), 'harbour.png')], ['Accept' => 'application/json'])->assertOk()->json('token');
        assert(is_string($token));
        $file = fn (mixed $print, bool $sealed = false): TestResponse => postJson("{$url}/actions/file-print", ['print' => $print, 'sealed' => $sealed]);

        $file(photo())->assertUnprocessable()->assertJsonValidationErrors(['print' => 'The selected print is invalid.']);
        $file($token, sealed: true)->assertUnprocessable()->assertJsonValidationErrors('sealed');
        expect(Storage::disk('local')->allFiles())->toHaveCount(2);

        $file($token)->assertRedirect();
        expect(Storage::disk('public')->allFiles('prints'))->toBe(['prints/harbour.png'])->and(Storage::disk('local')->allFiles())->toHaveCount(1)
            ->and(fn () => Upload::take($token))->toThrow(LogicException::class, 'no such action runs here');
    });

    it('comes through the pages alone, so no program runs the action', function () {
        [, $editor, $article] = gazette();
        $token = WireTestCase::token($editor, 'gazette');
        foreach ([[], ['print' => 'a-token', 'sealed' => false]] as $input) {
            WireTestCase::wire($token, 'POST', '/gazette/forge/api/articles/actions/file-print', ['selection' => ['keys' => [$article->id]], 'input' => $input])
                ->assertStatus(406);
        }
    });
});

it('imports what the class reads from a cell', function () {
    [, $editor, $article] = gazette();
    from('http://localhost'.GAZETTE)->post(GAZETTE.'/imports', ['file' => UploadedFile::fake()->createWithContent('articles.csv', implode("\n", [
        'Title,Issue,Author,Stickers',
        'Forge,June,Ada Lovelace,star | moon',
        'Tides,June,Ada Lovelace,',
        'Ashes,June,Ada Lovelace,star|burnt',
    ]))], ['X-Inertia' => 'true', 'X-Inertia-Version' => version('gazette')])->assertRedirect();
    expect(extras($article, 'sticker'))->toBe(['star', 'moon'])
        ->and(Article::query()->pluck('title')->sort()->values()->all())->toBe(['Forge', 'Tides'])
        ->and(data_get(told($editor), 'body'))->toBe('2 rows imported. 1 row failed.');
});

it("keeps the values of an owner's records", function () {
    [, , $article] = gazette();
    [, , $foreign] = gazette(slug: 'anvil');
    switchTo(Editor::query()->findOrFail($article->author_id));
    $other = $article->replicate()->fill(['issue_id' => issue(Publication::query()->where('slug', 'forge')->sole(), 'July')->id]);
    $other->save();
    Extra::put($article, 'sticker', ['star']);
    $list = "/gazette/forge/issues/{$article->issue_id}/relations/articles";
    getJson("{$list}/{$article->id}")->assertOk()->assertJsonPath('record.stickers', ['star'])->assertJsonPath('record.slots', []);
    getJson("{$list}/fields/slots/options?record={$article->id}")->assertOk()->assertJsonPath('optionGroups.0.options.1.label', 'Right of Forge');
    getJson("{$list}/fields/slots/options?record={$other->id}")->assertNotFound();
    getJson("{$list}/fields/slots/options?record={$foreign->id}")->assertNotFound();
    getJson("{$list}/fields/stickers/options?search=moon")->assertOk()->assertJsonPath('0.value', 'moon');

    from('/gazette/forge/issues')->patch("{$list}/{$article->id}", ['title' => 'Forge', 'stickers' => ['moon'], 'slots' => ['left']])->assertSessionHasNoErrors();
    from('/gazette/forge/issues')->patch("{$list}/{$other->id}", ['title' => 'Forge', 'stickers' => ['moon']])->assertNotFound();
    from('/gazette/forge/issues')->post($list, ['title' => 'Tides', 'stickers' => ['7']]);
    expect([extras($article, 'sticker'), extras($article, 'slot'), extras($other, 'sticker')])->toBe([['moon'], ['left'], []]);
});

describe('a program', function () {
    it('reads and writes the values under the same rules', function () {
        [$publication, $chief, $article] = gazette();
        Extra::put($article, 'quota', ['12']);
        $token = WireTestCase::token($chief, 'gazette');
        $path = "/gazette/forge/api/articles/{$article->id}";
        $read = WireTestCase::wire($token, 'GET', $path)->assertOk()->assertJsonPath('quota', 12)->assertJsonPath('stickers', null);
        $tag = (string) $read->headers->get('ETag');

        WireTestCase::wire($token, 'PATCH', $path, ['stickers' => ['burnt']], ['If-Match' => $tag])->assertUnprocessable()->assertJsonPath('errors.0.pointer', '/stickers/0');
        WireTestCase::wire($token, 'PATCH', $path, ['stickers' => ['star']], ['If-Match' => $tag])->assertOk()->assertJsonPath('stickers', ['star']);
        WireTestCase::wire($token, 'PATCH', $path, ['quota' => 5], ['If-Match' => $tag])->assertStatus(412)->assertJsonPath('record.stickers', ['star']);

        $editor = WireTestCase::token($plain = editor($publication), 'gazette');
        WireTestCase::wire($editor, 'GET', $path)->assertOk()->assertJsonMissingPath('quota')->assertJsonPath('stickers', ['star']);
        WireTestCase::wire($editor, 'PATCH', $path, ['quota' => 5], ['If-Match' => '*'])->assertUnprocessable();
        $plain->update(['role' => 'proofreader']);
        WireTestCase::wire($editor, 'PATCH', $path, ['stickers' => []], ['If-Match' => '*'])->assertForbidden();
        expect([extras($article, 'quota'), extras($article, 'sticker')])->toBe([['12'], ['star']]);
        WireTestCase::wire(WireTestCase::token(editor(publication('anvil')), 'gazette'), 'GET', $path)->assertNotFound();
    });

    it('is told what each value is', function () {
        [, $chief, $article] = gazette();
        $token = WireTestCase::token($chief, 'gazette');
        $path = '/gazette/forge/mcp';
        $described = (string) tool($token, 'describe-resources', ['resource' => 'articles'], path: $path)->assertOk()->getContent();
        expect(stripslashes($described))->toContain('What is stuck on the page.')
            ->and((string) WireTestCase::wire($token, 'GET', '/gazette/forge/api/openapi.json')->assertOk()->getContent())->toContain('What is stuck on the page.');

        $key = ['resource' => 'articles', 'key' => (string) $article->id];
        $read = tool($token, 'get-record', $key, path: $path)->assertJsonPath('result.structuredContent.attributes.stickers', null);
        tool($token, 'update-record', [...$key, 'values' => ['stickers' => ['moon']], 'version' => $read->json('result.structuredContent.version')], path: $path)->assertJsonPath('result.isError', false);
        expect(extras($article, 'sticker'))->toBe(['moon']);
    });
});

it('refuses to boot with a value that no form can keep', function (string $case, string $problem) {
    $resource = new class extends GazetteArticleResource
    {
        public string $case = '';

        public function form(Columns $article): Form
        {
            return Form::make([TextInput::make($article->title), match ($this->case) {
                'column' => CustomField::related($article->section, new Stickers, 'StickerPicker'),
                'relation' => CustomField::related($article->input('issue'), new Stickers, 'StickerPicker'),
                'options' => CheckboxList::related($article->input('slots'), new Slots)->options(['a' => 'A']),
                'uploads' => CustomField::make($article->featured, 'PhotoUpload')->uploads(FileRules::make()),
                default => CustomField::related($article->input('photos'), new Photos, 'PhotoUpload')->uploads(FileRules::make()->maxSize(0)),
            }]);
        }
    };
    $resource->case = $case;
    expect(faults([$resource]))->toContain($problem);
})->with([
    ['column', 'name it with `input()`'],
    ['relation', 'has a column or a relation of that name'],
    ['options', 'offers what its related value does: drop `options()`'],
    ['uploads', 'uploads files, which only `CustomField::related()`'],
    ['size', 'takes files of a size under one'],
]);

it('asks a panel that draws nothing for no component', function () {
    $of = fn (Panel $panel) => fn () => app(PanelChecks::class)->run($panel->definition(), PanelResources::build($panel->definition(), app()));
    $panel = fn (): Panel => Panel::make('one')->accessFor('open-admin')->tenant(Publication::class)->accessTokens()->api(Api::make())->databaseNotifications()->resources([GazetteArticleResource::class, GazetteIssueResource::class, StaffResource::class]);
    expect($of($panel()->withoutUi()))->not->toThrow(InvalidDeclarations::class)
        ->and($of($panel()->renderer(PlainRenderer::class)))->toThrow(InvalidDeclarations::class, 'shows the component [StickerPicker]');
});

it('refuses to boot with the name of a column', function () {
    $resource = new class extends GazetteArticleResource
    {
        public function form(Columns $article): Form
        {
            return Form::make([TextInput::make($article->title), CustomField::related($article->input('section'), new Stickers, 'StickerPicker')]);
        }
    };
    expect(fn () => app(Declarations::class)->checkWithSchema([$resource]))->toThrow(InvalidDeclarations::class, 'has a column or a relation of that name');
});

it("refuses to boot with the class's own problems, and an import of what no cell holds", function () {
    Stickers::$problems = ['the album is lost.'];
    $resource = new class extends GazetteArticleResource
    {
        public function import(Columns $article): Importer
        {
            return Importer::make([ImportColumn::make($article->title), ImportColumn::make($article->input('quota')), ImportColumn::make($article->input('stickers'))])->resolveRecord($article->input('stickers'));
        }
    };
    expect(faults([$resource]))->toContain('the album is lost.', Quota::class.' reads none from a cell: implement ImportsValue.', 'resolveRecord() finds records by [stickers]');
});
