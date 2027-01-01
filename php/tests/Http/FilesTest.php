<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Files\EntryFile;
use Halogen\Form\Form;
use Halogen\Http\RecordEntries;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Tests\ArchiveTestCase;
use Halogen\Tests\Fixtures\Archive\Binder;
use Halogen\Tests\Fixtures\Archive\Paper;
use Halogen\Tests\Fixtures\Archive\Scan;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Facades\Storage;
use League\Flysystem\FileAttributes;
use League\Flysystem\Filesystem;
use League\Flysystem\Local\LocalFilesystemAdapter as Adapter;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\freezeSecond;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\json;
use function Pest\Laravel\travel;
use function Pest\Laravel\travelTo;

uses(ArchiveTestCase::class);

/** @return array<string, mixed> The page's props, as the browser reads them. */
function shown(string $url): array
{
    /** @var array<string, mixed> */
    return get($url)->assertOk()->inertiaProps();
}

/** The text that a page's props hold there. */
function shownAt(string $url, string|int ...$path): string
{
    $text = data_get(shown($url), $path);

    return is_string($text) ? $text : throw new UnexpectedValueException("The page [{$url}] shows no text there.");
}

/**
 * Each surface that shows a file, with what it answers.
 *
 * @return array<string, Closure(int, int): string>
 */
function surfaces(): array
{
    $page = fn (string $url): string => (string) json_encode(shown($url));

    return [
        'the list' => fn (int $paper): string => $page('/archive/papers'),
        'a lens' => fn (): string => $page('/archive/papers/lenses/shelf'),
        'an opened row' => fn (int $paper): string => (string) getJson("/archive/papers/{$paper}/expansion")->assertOk()->getContent(),
        'the edit page' => fn (int $paper): string => $page("/archive/papers/{$paper}/edit"),
        'the view modal' => fn (int $paper): string => (string) getJson("/archive/papers/{$paper}/record-view")->assertOk()->getContent(),
        'a simple list' => fn (): string => $page('/archive/binders'),
        'the edit modal' => fn (int $paper, int $binder): string => $page("/archive/binders?edit={$binder}"),
        'the form of an option' => fn (int $paper, int $binder): string => (string) getJson("/archive/papers/fields/binder_id/option-form/{$binder}")->assertOk()->getContent(),
        'the content of an action' => fn (int $paper, int $binder): string => (string) getJson("/archive/binders/{$binder}/action-modal?action=inspect")->assertOk()->getContent(),
        'the modal of a relation manager' => fn (int $paper, int $binder): string => (string) getJson('/archive/binders/'.binder(['name' => 'Outer', 'id' => 900])->id."/relations/inner/{$binder}")->assertOk()->getContent(),
        'the items of an infolist' => fn (int $paper, int $binder): string => $page('/archive/binders/'.binder(['name' => 'Outer', 'id' => 900])->id),
        'the table of a select' => fn (): string => (string) getJson('/archive/papers/fields/binder_id/table')->assertOk()->getContent(),
    ];
}

/** @return list<string> */
function links(string $answer): array
{
    preg_match_all('#/archive/uploads/(?:file|pdf|download)\?[^"]+#', stripslashes($answer), $links);

    return $links[0];
}

it('signs a private file on each surface for a user who may view its record', function (string $surface) {
    [$paper, $binder] = archive(isSecret: true);
    actingAs(user('admin'));

    $links = links(surfaces()[$surface]($paper, $binder));

    expect($links)->not->toBe([]);
    foreach (array_filter($links, fn (string $link): bool => ! str_contains($link, 'gone.pdf')) as $link) {
        get($link)->assertOk()->assertHeader('X-Content-Type-Options', 'nosniff');
    }
})->with(['the list', 'a lens', 'an opened row', 'the edit page', 'the view modal', 'a simple list', 'the edit modal', 'the form of an option', 'the table of a select', 'the content of an action', 'the modal of a relation manager', 'the items of an infolist']);

it('signs none on any surface for a user who may not', function (string $surface) {
    [$paper, $binder] = archive(isSecret: true);
    actingAs(user('editor'));

    $answer = stripslashes(surfaces()[$surface]($paper, $binder));

    expect(links($answer))->toBe([])->and($answer)->not->toContain('signature=');
})->with(['the list', 'a lens', 'an opened row', 'the edit page', 'a simple list', 'the edit modal', 'the form of an option', 'the table of a select', 'the content of an action', 'the modal of a relation manager', 'the items of an infolist']);

it('opens a row without the files of a record that its user may not view', function () {
    [$paper] = archive(isSecret: true);
    actingAs(user('editor'));

    expect(getJson("/archive/papers/{$paper}/expansion")->assertOk()->json('values'))->toBe(['cover' => null, 'scans' => []]);
});

it('signs none on the create pages', function () {
    actingAs(user('admin'));

    expect(json_encode(shown('/archive/papers/create')))->not->toContain('signature')
        ->and(getJson('/archive/papers/fields/binder_id/option-form')->assertOk()->json())->toMatchArray(['fileUrls' => [], 'downloadUrls' => [], 'fileDetails' => []]);
});

it('refuses the View page, and then its entries show files', function () {
    [$paper] = archive(isSecret: true);
    actingAs(user('editor'));
    get("/reading/papers/{$paper}")->assertForbidden();
    getJson("/reading/papers/{$paper}/record-view")->assertForbidden();

    switchTo(user('admin', 'grace@example.com'));
    $page = "/reading/papers/{$paper}";
    $scans = data_get(shown($page), 'record.scans');
    expect(array_column((array) getJson("{$page}/record-view")->assertOk()->json('resource.infolist.components'), 'name'))->toBe(['cover', 'scans', 'poster'])
        ->and(getJson("{$page}/record-view")->json('record.scans.0.name'))->toBe('Ledger 1.pdf');

    expect(shownAt($page, 'record', 'cover'))->toStartWith('/reading/uploads/file?')
        ->and(shownAt($page, 'record', 'poster'))->toStartWith('/storage/posters/')
        ->and(data_get($scans, 0))->toMatchArray(['name' => 'Ledger 1.pdf', 'size' => strlen(ArchiveTestCase::PDF), 'type' => 'application/pdf', 'viewer' => 'pdf'])
        ->and(array_keys((array) data_get($scans, 1)))->toEqualCanonicalizing(['name', 'downloadUrl', 'expiresAt', 'size'])
        ->and(data_get($scans, 2))->toBe(['name' => 'gone.pdf']);

    Storage::disk('local')->delete(kept('covers', 'a', 'png'));
    expect(data_get(shown($page), 'record.cover'))->toBeNull();
});

it('withholds an entry with the ability that decides on it', function () {
    [$paper] = archive(isSecret: false);
    actingAs(user('editor'));

    $props = shown("/reading/papers/{$paper}");

    expect(array_column((array) data_get($props, 'resource.infolist.components'), 'name'))->toBe(['cover', 'scans'])
        ->and($props['record'])->not->toHaveKey('poster')
        ->and($props)->not->toHaveKeys(['fileUrls', 'downloadUrls']);
});

it('shows a simple resource its infolist beside its relation managers', function () {
    [, $binder] = archive(isSecret: false);
    actingAs(user('editor'));

    $props = shown('/archive/binders/'.binder(['name' => 'Outer', 'id' => 900])->id);

    expect(data_get($props, 'record.label'))->toBe([])
        ->and(array_column((array) data_get($props, 'resource.infolist.components'), 'name'))->toBe(['label', 'inner'])
        ->and(data_get($props, 'relationManagers.0.name'))->toBe('inner')
        ->and(shownAt("/archive/binders/{$binder}", 'record', 'label', 0, 'url'))->toStartWith('/archive/uploads/file?');
});

it("guards the files of a list's items by the policy of the record that lists them", function (string $role, int $links) {
    $path = kept('scans', 'a', 'pdf');
    $paper = paper(['scans' => [$path], 'secret' => true]);
    $paper->forceFill(['scan_names' => [['path' => $path, 'name' => 'Ledger 1.pdf']]])->save();
    $resource = new /** @extends Halogen\Resource<Model> */ class extends Resource
    {
        protected string $model = Paper::class;

        public function form(Columns $paper): Form
        {
            return Form::make([]);
        }

        public function table(Columns $paper): Table
        {
            return Table::make([]);
        }
    };
    $infolist = Infolist::make([RepeatableEntry::make((new Columns(Paper::class))->scan_names)->schema(Scan::class, fn (Columns $scan): array => [
        FileEntry::make($scan->path)->disk('local')->fileNames($scan->name),
    ])]);
    actingAs(user($role));
    // A request makes the panel current.
    get('/archive/papers')->assertOk();

    $viewed = app(RecordEntries::class)->infolist($resource, $infolist, $paper);
    $shown = (string) json_encode($viewed->states);

    expect(links($shown))->toHaveCount($links)->and(str_contains($shown, 'Ledger 1.pdf'))->toBe($links > 0);
})->with([['admin', 2], ['editor', 0]]);

it('lists the files that a call loads for the record, for whoever may view it', function (string $role, int $links) {
    $path = kept('scans', 'a', 'pdf');
    $paper = paper(['secret' => true]);
    $entry = FileEntry::loaded('documents', fn (Collection $papers): array => $papers->mapWithKeys(fn (Paper $paper): array => [$paper->id => [new EntryFile($path, 'Ledger 1.pdf'), new EntryFile($path)]])->all())->disk('local');
    expect($entry->problems())->toBe([])
        ->and(implode($entry->fileNames((new Columns(Paper::class))->scan_names)->problems()))->toContain('leave out fileNames()');
    $resource = new /** @extends Halogen\Resource<Model> */ class extends Resource
    {
        protected string $model = Paper::class;

        public function form(Columns $paper): Form
        {
            return Form::make([]);
        }

        public function table(Columns $paper): Table
        {
            return Table::make([]);
        }
    };
    actingAs(user($role));
    get('/archive/papers')->assertOk();

    $viewed = app(RecordEntries::class)->infolist($resource, Infolist::make([$entry]), $paper);
    $shown = (string) json_encode($viewed->states);

    expect(links($shown))->toHaveCount($links)->and(str_contains($shown, '"name":"Ledger 1.pdf"'))->toBe($links > 0);
})->with([['admin', 4], ['editor', 0]]);

it('serves a PDF in a page of its own, without a session', function () {
    [$paper] = archive(isSecret: false);
    actingAs(user('editor'));
    $url = shownAt("/reading/papers/{$paper}", 'record', 'scans', 0, 'url');
    auth()->logout();

    $response = get($url)->assertOk()->assertHeaderMissing('Set-Cookie');

    expect($url)->toStartWith('/reading/uploads/pdf?')->and(collect([
        'content-type', 'content-disposition', 'x-content-type-options', 'content-security-policy', 'referrer-policy',
    ])->mapWithKeys(fn (string $name): array => [$name => $response->headers->get($name)])->all())->toBe([
        'content-type' => 'application/pdf',
        'content-disposition' => "inline; filename*=UTF-8''Ledger%201.pdf",
        'x-content-type-options' => 'nosniff',
        'content-security-policy' => "default-src 'none'; base-uri 'none'; form-action 'none'",
        'referrer-policy' => 'no-referrer',
    ])->and($response->headers->get('cache-control'))->toBe('no-store, private');
    get($url, ['Range' => 'bytes=0-4'])->assertStatus(206)->assertHeader('Content-Range', 'bytes 0-4/'.strlen(ArchiveTestCase::PDF));
});

it('serves no link that the panel did not write, or that is over', function () {
    freezeSecond();
    [$paper] = archive(isSecret: false);
    actingAs(user('editor'));
    $url = shownAt("/archive/papers/{$paper}/edit", 'fileUrls', 'cover', kept('covers', 'a', 'png'));
    get($url)->assertOk();

    get(str_replace(str_repeat('a', 40), str_repeat('b', 40), $url))->assertNotFound();
    get(str_replace('disk=local', 'disk=public', $url))->assertNotFound();
    get(str_replace('/uploads/file', '/uploads/download', $url))->assertNotFound();
    get(str_replace('/archive/', '/reading/', $url))->assertNotFound();
    get('/archive/uploads/pdf?file=covers/a.png')->assertNotFound();
    get('/archive/uploads/pdf')->assertNotFound();
    travel(29)->minutes();
    get($url)->assertOk();
    // The link still works in the second it ends, 35 minutes on at the latest.
    travel(7)->minutes();
    get($url)->assertNotFound();
});

it('reads the file from the signed address, whatever the body names', function () {
    [$paper] = archive(isSecret: false);
    actingAs(user('editor'));
    $url = shownAt("/archive/papers/{$paper}/edit", 'fileUrls', 'cover', kept('covers', 'a', 'png'));
    Storage::disk('local')->put('payroll.csv', 'private');

    $response = json('GET', $url, ['disk' => 'local', 'file' => 'payroll.csv', 'name' => 'payroll.csv'])->assertOk();

    expect($response->headers->get('Content-Type'))->toBe('image/png')
        ->and($response->headers->get('Content-Disposition'))->not->toContain('payroll');
});

it('never shows an SVG, a page or a script in the panel', function (string $contents, string $as, string $type) {
    $path = kept('scans', 'a', 'pdf');
    $paper = paper(['scans' => [$path]]);
    actingAs(user('editor'));
    $url = $as === 'pdf' ? shownAt("/archive/papers/{$paper->id}/edit", 'fileDetails', 'scans', $path, 'url') : shownAt("/archive/papers/{$paper->id}/edit", 'fileUrls', 'scans', $path);
    // The file changes once its link is out.
    Storage::disk('local')->put($path, $contents);

    $response = get($url);
    if ($as === 'pdf') {
        $response->assertNotFound();

        return;
    }
    $response->assertOk()->assertHeader('Content-Type', $type)->assertHeader('X-Content-Type-Options', 'nosniff')
        ->assertHeader('Content-Security-Policy', "default-src 'none'; base-uri 'none'; form-action 'none'; sandbox");
    expect($response->headers->get('Content-Disposition'))->toStartWith('attachment; ');
})->with([
    [ArchiveTestCase::SVG, 'file', 'image/svg+xml'],
    [ArchiveTestCase::SVG, 'pdf', ''],
    ['<!DOCTYPE html><html><script>alert(1)</script></html>', 'file', 'application/octet-stream'],
    ['<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"><script/></html>', 'file', 'application/octet-stream'],
    ["\xEF\xBB\xBF<html>".ArchiveTestCase::PDF, 'pdf', ''],
]);

it('gives a page that loads again the links that it has', function () {
    travelTo('2026-12-28 09:01:12');
    archive(isSecret: false);
    actingAs(user('editor'));
    $links = links((string) json_encode(shown('/archive/papers')));

    travelTo('2026-12-28 09:04:59');
    expect($links)->not->toBe([])->and(links((string) json_encode(shown('/archive/papers'))))->toBe($links);
    travelTo('2026-12-28 09:05:00');
    expect(links((string) json_encode(shown('/archive/papers'))))->not->toBe($links);
});

it('asks the disk once for each image that opens', function () {
    $scans = [kept('scans', 'a', 'png'), kept('scans', 'b', 'png')];
    array_map(fn (string $scan) => Storage::disk('local')->put($scan, png()), $scans);
    paper(['scans' => $scans]);
    $remote = new class(Storage::disk('local')->path('')) extends Adapter
    {
        /** @var list<string> */
        public array $asked = [];

        public function fileExists(string $location): bool
        {
            $this->asked[] = "exists {$location}";

            return parent::fileExists($location);
        }

        public function fileSize(string $path): FileAttributes
        {
            $this->asked[] = "size {$path}";

            return parent::fileSize($path);
        }

        public function readStream(string $path)
        {
            $this->asked[] = "read {$path}";

            return parent::readStream($path);
        }
    };
    Storage::set('local', new FilesystemAdapter(new Filesystem($remote), $remote));
    actingAs(user('editor'));

    $images = links((string) json_encode(shown('/archive/papers')));

    expect($images)->toHaveCount(2)
        ->and($remote->asked)->toBe(["read {$scans[0]}", "read {$scans[1]}"]);
});

it('streams a file of a disk that is not local, without a file of its own', function () {
    $path = kept('covers', 'a', 'png');
    $paper = paper(['cover' => $path]);
    $remote = new Adapter(Storage::disk('local')->path(''));
    Storage::set('local', new FilesystemAdapter(new Filesystem($remote), $remote));
    actingAs(user('editor'));

    $url = shownAt("/archive/papers/{$paper->id}/edit", 'fileUrls', 'cover', $path);
    expect(get($url)->assertOk()->assertHeader('Content-Type', 'image/png')->streamedContent())->toBe(png());

    Session::regenerateToken();
    Pest\Laravel\patchJson("/archive/papers/{$paper->id}", ['title' => $paper->title, 'cover' => token(sent(png()))])->assertRedirect();
    Storage::disk('local')->assertMissing($path);
});

/** @return array{int, int} The IDs of a paper and of a binder with files. */
function archive(bool $isSecret): array
{
    [$pdf, $text] = [kept('scans', 'a', 'pdf'), kept('scans', 'b', 'txt')];
    $paper = paper([
        'cover' => kept('covers', 'a', 'png'), 'scans' => [$pdf, $text], 'scan_names' => [$pdf => 'Ledger 1.pdf', $text => 'Notes.txt'],
        'poster' => kept('posters', 'a', 'png'), 'secret' => $isSecret,
    ]);
    Storage::disk('local')->put($text, 'Plain words.');
    $paper->update(['scans' => [$pdf, $text, 'scans/gone.pdf']]);
    Storage::disk('local')->put($label = kept('labels', 'a', 'png'), png());
    $binder = binder(['label' => $label, 'secret' => $isSecret, 'binder_id' => 900]);

    return [$paper->id, $binder->id];
}
