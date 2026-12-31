<?php

declare(strict_types=1);

use Halogen\Tests\FestivalTestCase;
use Halogen\Tests\Fixtures\Festival\Band;
use Halogen\Tests\Fixtures\Festival\Festival;
use Illuminate\Support\Facades\Storage;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(FestivalTestCase::class);

beforeEach(fn () => actingAs(user('editor')));

const EDITOR = '/festival/festivals/fields/programme';

/** The content that a save of this one stores. */
function saved(string $programme): ?string
{
    $festival = festival();
    patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'programme' => $programme])->assertRedirect();

    return $festival->refresh()->programme;
}

it('stores the content without what could run in it', function () {
    expect(saved('<p onclick="steal()">Read <strong>this</strong>.</p><script>steal()</script><iframe src="https://evil.test"></iframe><p><a href="javascript:steal()">Win</a></p>'))
        ->toBe('<p>Read <strong>this</strong>.</p><p><a rel="noopener noreferrer nofollow">Win</a></p>')
        ->and(saved('<p>  </p>'))->toBe('');
});

it('stores an image that the editor attaches, and signs its URL for the page', function () {
    $token = waiting('programme', png());
    $content = (string) saved("<p><img data-id=\"{$token}\" src=\"blob:https://forge.test/1\" alt=\"Stage\"></p>");

    preg_match('#data-id="(programmes/[A-Za-z0-9]{40}\.png)"#', $content, $match);
    $path = $match[1] ?? '';
    expect($content)->toBe("<p><img data-id=\"{$path}\" alt=\"Stage\"></p>");
    Storage::disk('local')->assertExists($path);

    $festival = Festival::query()->sole();
    $url = ((array) (edited($festival, 'fileUrls')['programme'] ?? []))[$path] ?? null;
    assert(is_string($url));
    get($url)->assertOk();

    patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'programme' => '<p>None</p>'])->assertRedirect();
    Storage::disk('local')->assertMissing($path);
});

it('takes no image of another record, field or user', function (Closure $file) {
    festival(['programme' => '<p><img data-id="'.kept('programmes', 'c', 'png').'"></p>']);
    $festival = festival();

    $name = $file();
    assert(is_string($name));

    patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'programme' => "<p><img data-id=\"{$name}\"></p>"])->assertJsonValidationErrors('programme');
})->with([
    'another record\'s' => [fn (): string => kept('programmes', 'c', 'png')],
    'another field\'s' => [fn (): string => waiting('speakers.photo', png())],
    'another user\'s' => [function (): string {
        $token = waiting('programme', png());
        switchTo(user('editor', 'grace@example.com'));

        return $token;
    }],
]);

it('gives an attached image of Markdown its public URL', function () {
    $token = waiting('notes', png());
    $festival = festival();
    patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'notes' => "See ![the stage]({$token})."])->assertRedirect();

    preg_match('#^See !\[the stage\]\((.+)\)\.$#', (string) $festival->refresh()->notes, $match);
    $path = collect(Storage::disk('public')->allFiles('notes'))->sole();
    expect($match[1] ?? null)->toBe(Storage::disk('public')->url($path));

    patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'notes' => 'None'])->assertRedirect();
    Storage::disk('public')->assertMissing($path);
});

it('checks the form of a block, and shows what it draws', function () {
    getJson(EDITOR.'/blocks/band-card')->assertOk()->assertJsonPath('heading', 'Band card')->assertJsonPath('form.components.0.name', 'name');
    postJson(EDITOR.'/blocks/band-card', ['name' => str_repeat('a', 21)])->assertJsonValidationErrors('name');
    postJson(EDITOR.'/blocks/band-card', ['name' => ' <Ada> ', 'admin' => true])->assertOk()
        ->assertExactJson(['config' => ['name' => '<Ada>', 'caption' => null], 'preview' => '<b>&lt;Ada&gt;</b>']);
    getJson(EDITOR.'/blocks/meetup-card')->assertNotFound();
    getJson('/festival/festivals/fields/title/blocks/band-card')->assertNotFound();
});

it('draws a stored block without the rules of its form, unless its class refuses it', function () {
    $long = str_repeat('a', 21);
    postJson(EDITOR.'/blocks/band-card/preview', ['name' => $long, 'caption' => ''])->assertOk()->assertJsonPath('preview', "<b>{$long}</b>")->assertJsonPath('config.caption', '');
    postJson(EDITOR.'/blocks/band-card/preview', ['caption' => 'x'])->assertUnprocessable();
});

it('finds the records that the user may mention', function () {
    $ada = Band::query()->create(['name' => 'Ada']);
    Band::query()->create(['name' => 'Grace']);
    Band::query()->create(['name' => 'Adam', 'secret' => true]);

    getJson(EDITOR.'/mentions?search=ad')->assertExactJson([['value' => (string) $ada->id, 'label' => 'Ada']]);
    getJson('/festival/festivals/fields/notes/mentions')->assertNotFound();
});

it('shows the content as sanitized HTML, with its blocks and a signed URL for each image', function () {
    $path = kept('programmes', 'a', 'png');
    Storage::disk('local')->put($path, png());
    $festival = festival([
        'programme' => "<p onclick=\"steal()\">Read <strong>this</strong>.</p><script>steal()</script><img data-id=\"{$path}\" alt=\"Stage\">"
            .'<div data-type="customBlock" data-id="band-card" data-config="{&quot;name&quot;:&quot;&lt;Ada&gt;&quot;}"></div><div data-type="customBlock" data-id="unknown" data-config="{}"></div>',
        'notes' => "**Doors** at 19:00.\n\n<script>steal()</script>",
    ]);
    $shown = get("/festival/festivals/{$festival->id}")->assertOk();
    $programme = $shown->inertiaProps('record.programme');
    assert(is_string($programme));

    expect($programme)->toStartWith('<p>Read <strong>this</strong>.</p><img ')->toEndWith('<b>&lt;Ada&gt;</b>')
        ->and((string) json_encode($shown->inertiaProps('record.notes')))->toContain('<strong>Doors<\/strong>');
    $shown->assertDontSee('steal()')->assertDontSee('unknown');
    preg_match('# src="([^"]+)"#', $programme, $source);
    get(html_entity_decode($source[1] ?? ''))->assertOk();

    $festival->forceFill(['programme' => '<p></p>'])->save();
    expect(get("/festival/festivals/{$festival->id}")->inertiaProps('record.programme'))->toBeNull();
});

it('leaves a content that the save did not change as it is stored', function () {
    $stored = '<p>Read <mark data-tone="loud">this</mark>.</p><video src="/stage.mp4"></video>';
    $festival = festival(['programme' => $stored]);
    $path = "/festival/festivals/{$festival->id}";

    patchJson($path, ['title' => 'Harvest', 'programme' => $stored])->assertRedirect();
    expect($festival->refresh()->only(['title', 'programme']))->toBe(['title' => 'Harvest', 'programme' => $stored]);

    patchJson($path, ['title' => 'Harvest', 'programme' => "{$stored}<p>More</p>"])->assertRedirect();
    expect($festival->refresh()->programme)->toBe('<p>Read <mark>this</mark>.</p><p>More</p>');
});
