<?php

declare(strict_types=1);

use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Declarations;
use Halogen\Files\FileName;
use Halogen\Files\Uploads;
use Halogen\Http\ResourceActions;
use Halogen\InvalidDeclarations;
use Halogen\Tests\ArchiveTestCase;
use Halogen\Tests\Fixtures\Archive\BinderResource;
use Halogen\Tests\Fixtures\Archive\Paper;
use Halogen\Tests\Fixtures\Archive\PaperResource;
use Halogen\Tests\Fixtures\Archive\ReadingPanelProvider;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Http\File;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Crypt;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Facades\Storage;
use League\Flysystem\Config;
use League\Flysystem\Filesystem;
use League\Flysystem\Local\LocalFilesystemAdapter;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;
use function Pest\Laravel\travel;

uses(ArchiveTestCase::class);

describe('a waiting upload', function () {
    it('goes to a private disk, and a save stores it under a name of its own', function () {
        actingAs(user('editor'));
        $token = token(sent(png(), '../Summer.PNG'));
        $waiting = Storage::disk('local')->allFiles(Uploads::DIRECTORY);
        expect($waiting)->toHaveCount(1)->and($token)->not->toContain($waiting[0]);

        postJson('/archive/papers', ['title' => 'Summer', 'cover' => $token])->assertRedirect();

        $paper = Paper::query()->sole();
        expect($paper->cover)->toMatch('#^covers/[A-Za-z0-9]{40}\.png$#')->and($paper->cover_name)->toBe('Summer.PNG')
            ->and(Storage::disk('local')->get((string) $paper->cover))->toBe(png())
            ->and(Storage::disk('local')->allFiles(Uploads::DIRECTORY))->toBe([]);
    });

    it('goes to a public bucket without the permission that AWS refuses by default', function (array $config, string $disk, string $field, ?string $sent) {
        $root = Storage::disk($disk)->path('');
        config(["filesystems.disks.{$disk}" => ['driver' => 'bucket', ...$config]]);
        $seen = [];
        Storage::extend('bucket', function (Application $app, array $config) use ($root, &$seen): FilesystemAdapter {
            $files = new class($root, $seen) extends LocalFilesystemAdapter
            {
                /** @param list<string|null> $seen */
                public function __construct(string $location, private array &$seen)
                {
                    parent::__construct($location);
                }

                public function writeStream(string $path, $contents, Config $config): void
                {
                    /** @var string|null $visibility */
                    $visibility = $config->get(Config::OPTION_VISIBILITY);
                    $this->seen[] = $visibility;
                    parent::writeStream($path, $contents, $config);
                }
            };

            return new FilesystemAdapter(new Filesystem($files, Arr::only($config, 'visibility')), $files, $config);
        });
        Storage::forgetDisk($disk);
        actingAs(user('admin'));

        postJson('/archive/papers', ['title' => 'Summer', $field => token(sent(png()), $field)])->assertRedirect();

        expect(end($seen))->toBe($sent);
    })->with([
        'by its policy' => [[], 'public', 'poster', null],
        'as the disk itself asks' => [['visibility' => 'public'], 'public', 'poster', 'public'],
        'and a private one as private' => [[], 'local', 'cover', 'private'],
    ]);

    it('belongs to its user, panel, session, field and day', function (Closure $other) {
        actingAs(user('editor'));
        $token = token(sent(png()));
        /** @var array{string, string, string} $attempt */
        $attempt = (array) $other($token) + ['archive', 'cover', $token];
        [$panel, $field, $sent] = $attempt;

        postJson("/{$panel}/papers", ['title' => 'Stolen', $field => $field === 'scans' ? [$sent] : $sent])->assertUnprocessable()->assertJsonValidationErrorFor($field);

        expect(Paper::query()->count())->toBe(0)->and(Storage::disk('local')->allFiles('covers'))->toBe([]);
    })->with([
        'another user' => [function (): array {
            switchTo(user('admin', 'grace@example.com'));

            return [];
        }],
        'another panel' => [fn (): array => ['reading']],
        'another session' => [function (): array {
            Session::regenerateToken();

            return [];
        }],
        'another field' => [fn (): array => [1 => 'scans']],
        'a day later' => [function (): array {
            travel(Uploads::LIFETIME_HOURS)->hours();

            return [];
        }],
        'another secret of the application' => [fn (string $token): array => [2 => Crypt::encryptString((string) json_encode([...(array) json_decode(Crypt::decryptString($token), true), 'purpose' => 'other']))]],
        'a changed token' => [fn (string $token): array => [2 => substr($token, 0, -6).'AAAAAA']],
        'the path of the waiting file' => [fn (): array => [2 => Storage::disk('local')->allFiles(Uploads::DIRECTORY)[0]]],
    ]);

    it('is taken once', function () {
        actingAs(user('editor'));
        $token = token(sent(png()));

        postJson('/archive/papers', ['title' => 'One', 'cover' => $token])->assertRedirect();
        postJson('/archive/papers', ['title' => 'Two', 'cover' => $token])->assertUnprocessable();
    });

    it('is deleted after a day', function () {
        actingAs(user('editor'));
        token(sent(png()));
        expect(Artisan::call('halogen:prune'))->toBe(0);
        expect(Storage::disk('local')->allFiles(Uploads::DIRECTORY))->toHaveCount(1);

        travel(Uploads::LIFETIME_HOURS + 1)->hours();
        expect(Artisan::call('halogen:prune'))->toBe(0);

        expect(Storage::disk('local')->allFiles(Uploads::DIRECTORY))->toBe([]);
    });

    it('comes from a user who may write its field', function () {
        $paper = paper();
        upload(sent(png()))->assertUnauthorized();

        actingAs(user('proofreader'));
        upload(sent(png()))->assertForbidden();
        upload(sent(png()), query: "&record={$paper->id}")->assertForbidden();

        switchTo(user('editor', 'grace@example.com'));
        upload(sent(png()), 'poster')->assertForbidden();
        upload(sent(png()), 'title')->assertNotFound();
        upload(sent(png()), 'nothing')->assertNotFound();
        upload(sent(png()), query: '&record=99')->assertNotFound();
        upload(sent(png()), query: '&action=publish')->assertNotFound();
        upload(sent(png()), query: "&record={$paper->id}")->assertOk();
        post('/archive/uploads?resource=nothing&field=cover', ['file' => sent(png())])->assertNotFound();
        expect(Storage::disk('local')->allFiles(Uploads::DIRECTORY))->toHaveCount(1);
    });

    it('is limited by the minute', function () {
        actingAs(user('editor'));
        foreach (range(1, 60) as $at) {
            upload(sent(png()), 'nothing')->assertNotFound();
        }

        upload(sent(png()))->assertTooManyRequests();
    });
});

describe('the rules of a file', function () {
    it('go by its content', function (string $field, string $contents, string $name, string $type, bool $passes) {
        actingAs(user('editor'));

        $response = upload(sent($contents, $name, $type), $field);

        $passes ? $response->assertOk() : $response->assertUnprocessable()->assertJsonValidationErrorFor('file');
    })->with([
        'an image under another name' => ['cover', png(), 'cover.txt', 'text/plain', true],
        'a page that says it is an image' => ['cover', '<!DOCTYPE html><html><script>alert(1)</script></html>', 'cover.png', 'image/png', false],
        'an SVG, which may hold a script' => ['cover', ArchiveTestCase::SVG, 'cover.svg', 'image/svg+xml', false],
        'an SVG that says it is a PNG' => ['cover', ArchiveTestCase::SVG, 'cover.png', 'image/png', false],
        'more than the size takes' => ['cover', png().str_repeat('0', 101 * 1024), 'cover.png', 'image/png', false],
        'a PDF' => ['scans', ArchiveTestCase::PDF, 'scan.exe', 'application/octet-stream', true],
        'an extension' => ['scans', 'Plain words.', 'notes.txt', 'text/plain', true],
        'a type of any image' => ['scans', png(), 'scan.png', 'image/png', true],
        'an archive that says it is a PDF' => ['scans', "PK\x03\x04".str_repeat("\0", 60), 'scan.pdf', 'application/pdf', false],
    ]);

    it('are checked again on the save', function () {
        actingAs(user('editor'));
        $token = token(sent(png()));
        Storage::disk('local')->put(Storage::disk('local')->allFiles(Uploads::DIRECTORY)[0], ArchiveTestCase::PDF);

        postJson('/archive/papers', ['title' => 'Swapped', 'cover' => $token])->assertUnprocessable()->assertJsonValidationErrorFor('cover');
    });

    it('count the files of a list', function () {
        actingAs(user('editor'));
        $tokens = array_map(fn (int $at): string => token(sent(ArchiveTestCase::PDF, "{$at}.pdf"), 'scans'), range(1, 4));

        postJson('/archive/papers', ['title' => 'Four', 'scans' => $tokens])->assertUnprocessable()->assertJsonValidationErrorFor('scans');
        postJson('/archive/papers', ['title' => 'Three', 'scans' => array_slice($tokens, 1)])->assertRedirect();

        $paper = Paper::query()->sole();
        expect($paper->scan_names)->toEqual(array_combine((array) $paper->scans, ['2.pdf', '3.pdf', '4.pdf']));
    });
});

describe('a write', function () {
    it('takes a path that the record holds in the field, and no other', function (string $field, mixed $value) {
        $other = paper(['cover' => kept('covers', 'b', 'png')]);
        $paper = paper(['cover' => kept('covers', 'a', 'png'), 'scans' => [kept('scans', 'a', 'pdf')]]);
        actingAs(user('editor'));

        patchJson("/archive/papers/{$paper->id}", ['title' => $paper->title, $field => $value])->assertUnprocessable()->assertJsonValidationErrorFor($field);

        expect($paper->refresh()->cover)->toBe(kept('covers', 'a', 'png'))->and($other->refresh()->cover)->toBe(kept('covers', 'b', 'png'));
    })->with([
        'another record\'s' => ['cover', kept('covers', 'b', 'png')],
        'another field\'s' => ['cover', kept('scans', 'a', 'pdf')],
        'the application\'s' => ['cover', '../../.env'],
        'a URL' => ['cover', 'https://example.com/a.png'],
        'one beside the record\'s' => ['scans', [kept('scans', 'a', 'pdf'), kept('covers', 'b', 'png')]],
        'a list in a list' => ['scans', [[kept('scans', 'a', 'pdf')]]],
        'an array for one file' => ['cover', [kept('covers', 'a', 'png')]],
    ]);

    it('keeps, orders and adds files', function () {
        [$first, $second] = [kept('scans', 'a', 'pdf'), kept('scans', 'b', 'pdf')];
        $paper = paper(['scans' => [$first, $second], 'scan_names' => [$first => 'First.pdf', $second => 'Second.pdf']]);
        actingAs(user('editor'));

        patchJson("/archive/papers/{$paper->id}", ['title' => $paper->title, 'scans' => [$second, token(sent(ArchiveTestCase::PDF, 'Third.pdf'), 'scans'), $first]])->assertRedirect();

        $scans = (array) $paper->refresh()->scans;
        expect($scans)->toHaveCount(3)->and([$scans[0], $scans[2]])->toBe([$second, $first])
            ->and($paper->scan_names)->toEqual([$second => 'Second.pdf', $scans[1] => 'Third.pdf', $first => 'First.pdf']);
        Storage::disk('local')->assertExists($scans);
    });

    it('never takes the names from the browser', function () {
        $path = kept('scans', 'a', 'pdf');
        $paper = paper(['scans' => [$path], 'scan_names' => [$path => 'First.pdf']]);
        actingAs(user('editor'));

        patchJson("/archive/papers/{$paper->id}", ['title' => $paper->title, 'scan_names' => [$path => 'Invoice.pdf']])->assertRedirect();
        patchJson("/archive/papers/{$paper->id}", ['title' => $paper->title, 'scans' => [$path], 'scan_names' => ['x' => 'Invoice.pdf']])->assertRedirect();

        expect($paper->refresh()->scan_names)->toBe([$path => 'First.pdf']);
    });

    it('leaves a field alone that the user may not change', function () {
        $paper = paper(['poster' => kept('posters', 'a', 'png')]);
        actingAs(user('editor'));

        patchJson("/archive/papers/{$paper->id}", ['title' => 'New', 'poster' => null])->assertRedirect();

        expect($paper->refresh()->poster)->toBe(kept('posters', 'a', 'png'));
    });

    it('stores nothing that a public disk serves as a page', function (string $contents, string $name, string $stored) {
        actingAs(user('admin'));

        postJson('/archive/papers', ['title' => 'Page', 'poster' => token(sent($contents, $name), 'poster')])->assertRedirect();

        expect(basename((string) Paper::query()->sole()->poster))->toBe($stored);
    })->with([
        'an SVG' => [ArchiveTestCase::SVG, 'logo.svg', 'logo-svg.bin'],
        'an SVG by another name' => [ArchiveTestCase::SVG, 'logo.png', 'logo.png.bin'],
        'an XML document' => ['<?xml version="1.0"?><feed xmlns="http://www.w3.org/2005/Atom"/>', 'feed.txt', 'feed.txt.bin'],
        'a page' => ['<!DOCTYPE html><html></html>', 'index.html', 'index-html.bin'],
        'a script' => ['<?php echo 1;', 'shell.php.jpg', 'shell-php-jpg.bin'],
        'an image that a server would run' => [png(), 'shell.php.png', 'shell-php-png.bin'],
        'a path' => [png(), '../../public/logo.png', 'logo.png'],
        'a hidden file' => [png(), '.htaccess', 'htaccess'],
    ]);
});

describe('the files on the disk', function () {
    it('are deleted once the save that replaces them is committed', function () {
        $old = kept('covers', 'a', 'png');
        $paper = paper(['cover' => $old]);
        actingAs(user('editor'));
        $token = token(sent(png()));

        DB::transaction(function () use ($paper, $token, $old): void {
            patchJson("/archive/papers/{$paper->id}", ['title' => $paper->title, 'cover' => $token])->assertRedirect();
            Storage::disk('local')->assertExists($old);
        });

        Storage::disk('local')->assertMissing($old)->assertExists((string) $paper->refresh()->cover);
    });

    it('stay when the save is rolled back, and what it stored goes', function () {
        $old = kept('covers', 'a', 'png');
        $paper = paper(['cover' => $old]);
        actingAs(user('editor'));
        $token = token(sent(png()));
        PaperResource::$fails = true;

        patchJson("/archive/papers/{$paper->id}", ['title' => $paper->title, 'cover' => $token])->assertServerError();

        expect($paper->refresh()->cover)->toBe($old)->and(Storage::disk('local')->allFiles('covers'))->toBe([$old]);

        // The upload still waits for the next try.
        PaperResource::$fails = false;
        patchJson("/archive/papers/{$paper->id}", ['title' => $paper->title, 'cover' => $token])->assertRedirect();
        Storage::disk('local')->assertMissing($old);
    });

    it('stay while another record holds them, or where no save stored them', function () {
        [$shared, $seeded] = [kept('covers', 'a', 'png'), 'covers/default.png'];
        [$paper, $other, $third] = [paper(['cover' => $shared]), paper(['cover' => $shared]), paper(['cover' => $seeded])];
        actingAs(user('editor'));

        patchJson("/archive/papers/{$paper->id}", ['title' => $paper->title, 'cover' => null])->assertRedirect();
        patchJson("/archive/papers/{$third->id}", ['title' => $third->title, 'cover' => null])->assertRedirect();
        Storage::disk('local')->assertExists([$shared, $seeded]);

        patchJson("/archive/papers/{$other->id}", ['title' => $other->title, 'cover' => null])->assertRedirect();
        Storage::disk('local')->assertMissing($shared);
    });

    it('go with their record, once it leaves the trash', function () {
        [$cover, $scan] = [kept('covers', 'a', 'png'), kept('scans', 'a', 'pdf')];
        $paper = paper(['cover' => $cover, 'scans' => [$scan]]);
        actingAs(user('editor'));

        postJson("/archive/papers/{$paper->id}/actions/delete")->assertRedirect();
        Storage::disk('local')->assertExists([$cover, $scan]);

        // A binder has no trash.
        [$kept, $gone] = [kept('labels', 'a', 'png'), kept('labels', 'b', 'png')];
        Storage::disk('local')->put($kept, png());
        Storage::disk('local')->put($gone, png());
        $binders = array_map(fn (string $label) => binder(['label' => $label]), [$kept, $gone]);
        postJson("/archive/binders/{$binders[1]->id}/actions/delete")->assertRedirect();
        Storage::disk('local')->assertExists($kept)->assertMissing($gone);
    });
});

describe('an action that uploads', function () {
    it('stores the files of its modal as it runs', function () {
        $paper = paper();
        actingAs(user('admin'));
        $query = "&record={$paper->id}&action=attach";
        $cover = upload(sent(png()), query: $query)->assertOk()->json('token');
        $scan = upload(sent(ArchiveTestCase::PDF, 'Ledger.pdf'), 'scans', query: $query)->assertOk()->json('token');

        postJson("/archive/papers/{$paper->id}/actions/attach", ['cover' => $cover, 'scans' => [$scan]])->assertRedirect();

        $paper->refresh();
        expect($paper->cover)->toMatch('#^covers/[A-Za-z0-9]{40}\.png$#')->and(array_values((array) $paper->scan_names))->toBe(['Ledger.pdf']);
        Storage::disk('local')->assertExists([(string) $paper->cover, ...(array) $paper->scans]);
        expect(Storage::disk('local')->allFiles(Uploads::DIRECTORY))->toBe([]);
    });

    it('takes an upload of its own modal alone', function (string $query, string $url) {
        paper();
        actingAs(user('admin'));
        $token = upload(sent(png()), query: $query)->assertOk()->json('token');

        postJson($url, ['title' => 'Stolen', 'cover' => $token])->assertUnprocessable()->assertJsonValidationErrorFor('cover');

        expect(Storage::disk('local')->allFiles('covers'))->toBe([]);
    })->with([
        'one of the form' => ['', '/archive/papers/1/actions/attach'],
        'one of another action' => ['&action=collect', '/archive/papers/1/actions/attach'],
        'one for the form' => ['&action=collect', '/archive/papers'],
    ]);

    it('takes no path, not even the one that its record holds', function () {
        $paper = paper(['cover' => kept('covers', 'a', 'png')]);
        actingAs(user('admin'));

        postJson("/archive/papers/{$paper->id}/actions/attach", ['cover' => $paper->cover])->assertUnprocessable()->assertJsonValidationErrorFor('cover');
        expect(getJson("/archive/papers/{$paper->id}/action-modal?action=attach")->assertOk()->json('fill'))->toBe(['title' => 'The index']);
    });

    it('takes a file from a user who may run it and sees the field', function () {
        $paper = paper();
        actingAs(user('proofreader'));
        upload(sent(png()), 'scans', query: "&record={$paper->id}&action=attach")->assertForbidden();
        upload(sent(png()), query: '&action=collect')->assertForbidden();

        switchTo(user('editor', 'grace@example.com'));
        upload(sent(png()), query: "&record={$paper->id}&action=attach")->assertNotFound();
        upload(sent(png()), query: '&action=attach')->assertNotFound();
        upload(sent(png()), 'scans', query: "&record={$paper->id}&action=attach")->assertUnprocessable();
        upload(sent(ArchiveTestCase::PDF), 'scans', query: "&record={$paper->id}&action=attach")->assertOk();
    });

    it('leaves no file where the run fails, and its upload waits for the next', function (string $query, string $url) {
        paper();
        actingAs(user('admin'));
        $token = upload(sent(png()), query: $query)->assertOk()->json('token');

        postJson($url, ['title' => 'fail', 'cover' => $token]);
        expect(Storage::disk('local')->allFiles('covers'))->toBe([])->and(Storage::disk('local')->allFiles(Uploads::DIRECTORY))->toHaveCount(1);

        postJson($url, ['title' => 'Again', 'cover' => $token])->assertRedirect();
        expect(Storage::disk('local')->allFiles('covers'))->toHaveCount(1)->and(Storage::disk('local')->allFiles(Uploads::DIRECTORY))->toBe([]);
    })->with([
        'on a record' => ['&record=1&action=attach', '/archive/papers/1/actions/attach'],
        'on none' => ['&action=collect', '/archive/papers/actions/collect'],
    ]);
});

it('refuses a file field where an action would never store what it takes', function (ActionKind $kind, bool $isDownload) {
    $attach = app(ResourceActions::class)->onRecord(new PaperResource, 'attach');
    expect(implode(' ', $attach->problems()))->not->toContain('takes files');
    $definition = $attach->own() ?? throw new LogicException;
    $placed = new BoundAction('attach', $kind, $isDownload ? $definition->downloads() : $definition, $attach->handler, $attach->form);

    expect(implode(' ', $placed->problems()))->toContain('takes files');
})->with(['on a selection' => [ActionKind::Bulk, false], 'before a download' => [ActionKind::Record, true]]);

it('copies a record without its files', function () {
    $cover = kept('covers', 'a', 'png');
    $paper = paper(['cover' => $cover]);
    actingAs(user('editor'));

    postJson("/archive/papers/{$paper->id}/actions/replicate")->assertRedirect();

    expect(Paper::query()->whereKeyNot($paper->id)->sole()->only(['title', 'cover']))->toBe(['title' => 'The index', 'cover' => null]);
    Storage::disk('local')->assertExists($cover);
});

it('cleans the name of a file', function (string $name, string $header) {
    expect(FileName::disposition('attachment', $name))->toBe("attachment; filename*=UTF-8''{$header}");
})->with([
    ["a\r\nSet-Cookie: x=1.pdf", 'aSet-Cookie%3A%20x%3D1.pdf'],
    ['a"; filename="b.exe', 'a%22%3B%20filename%3D%22b.exe'],
    ['../../etc/passwd', 'passwd'],
    ['C:\\Users\\ada\\cv.pdf', 'cv.pdf'],
    ["invoice\u{202E}fdp.exe", 'invoicefdp.exe'],
    ["caf\xE9.pdf", 'caf%3F.pdf'],
    ['Báo cáo.pdf', 'B%C3%A1o%20c%C3%A1o.pdf'],
    ['..', 'file'],
    ['', 'file'],
]);

it('gives a stored file the extension of its content', function () {
    file_put_contents($path = (string) tempnam(sys_get_temp_dir(), 'upload'), png());

    expect(FileName::stored('covers', new File($path), null))->toMatch('#^covers/[A-Za-z0-9]{40}\.png$#')
        ->and(FileName::isStored('covers', kept('covers', 'a', 'png')))->toBeTrue()
        ->and(FileName::isStored('covers', str_repeat('a', 40).'.png'))->toBeFalse()
        ->and(FileName::isStored('', 'covers/default.png'))->toBeFalse();
});

it('refuses to boot with uploads that wait where anyone reads them', function (string $disk, string $problem) {
    config(['filesystems.default' => $disk]);
    $panel = (new ReadingPanelProvider(app()))->panel()->definition();

    expect(fn () => app(Declarations::class)->check([new PaperResource, new BinderResource], $panel))->toThrow(InvalidDeclarations::class, $problem);
})->with([['public', 'a public disk'], ['nowhere', 'a disk that the application lacks']]);

it('boots the panels of files', function () {
    /** @var ArchiveTestCase $this */
    $this->assertPanelBoots('archive');
    $this->assertPanelBoots('reading');
});

it('stores an upload once where the create page and the edit page have a field each for its column', function () {
    actingAs(user('editor'));
    postJson('/reading/papers', ['title' => 'Summer', 'cover' => token(sent(png()), panel: 'reading')])->assertRedirect()->assertSessionHasNoErrors();
    $paper = Paper::query()->sole();
    $first = (string) $paper->cover;
    expect(Storage::disk('local')->allFiles('covers'))->toBe([$first]);

    patchJson("/reading/papers/{$paper->id}", ['title' => 'Autumn', 'cover' => token(sent(png(), 'autumn.png'), panel: 'reading')])->assertRedirect()->assertSessionHasNoErrors();
    $second = (string) $paper->refresh()->cover;
    expect($second)->not->toBe($first)->and($paper->cover_name)->toBe('autumn.png')->and(Storage::disk('local')->allFiles('covers'))->toBe([$second]);
});

it('deletes the files of a record that a relation manager deletes, which its own form leaves out', function () {
    $label = kept('labels', 'a', 'png');
    Storage::disk('local')->put($label, png());
    $outer = binder();
    $inner = binder(['binder_id' => $outer->id, 'label' => $label]);
    actingAs(user('editor'));

    postJson("/archive/binders/{$outer->id}/relations/inner/{$inner->id}/actions/delete")->assertRedirect();

    expect($inner->fresh())->toBeNull();
    Storage::disk('local')->assertMissing($label);
});

it('takes no file for a record that is locked', function () {
    $paper = paper(['title' => 'Sealed']);
    actingAs(user('editor'));

    upload(sent(png()), query: "&record={$paper->id}")->assertConflict()->assertJsonPath('message', 'It is under seal.');
    upload(sent(png()), query: "&record={$paper->id}&action=attach", field: 'scans')->assertUnprocessable();
    expect(Storage::disk('local')->allFiles(Uploads::DIRECTORY))->toBe([]);
});

describe('the form of a relation manager', function () {
    it('takes a file for a new record, and one in place of another', function () {
        actingAs(user('editor'));
        $binder = binder();
        $papers = "/archive/binders/{$binder->id}/relations/papers";
        $token = uploadToPapersOf($binder)->assertOk()->json('token');
        postJson($papers, ['title' => 'Summer', 'cover' => $token])->assertRedirect()->assertSessionHasNoErrors();
        $paper = $binder->papers()->sole();
        $first = (string) $paper->cover;
        expect(Storage::disk('local')->allFiles('covers'))->toBe([$first]);

        $opened = getJson("{$papers}/{$paper->id}")->assertOk();
        expect($opened->json('record.cover'))->toBe($first)
            ->and($opened->json('fileUrls.cover'))->toHaveKey($first)
            ->and($opened->json('downloadUrls.cover'))->toHaveKey($first);

        $next = uploadToPapersOf($binder, "&record={$paper->id}")->assertOk()->json('token');
        patchJson("{$papers}/{$paper->id}", ['title' => 'Autumn', 'cover' => $next])->assertRedirect()->assertSessionHasNoErrors();
        expect(Storage::disk('local')->allFiles('covers'))->toBe([$paper->refresh()->cover])->and($paper->cover)->not->toBe($first);
    });

    it('keeps a file of its own that another record holds, until none does', function () {
        actingAs(user('editor'));
        $binder = binder();
        $receipt = kept('receipts', 'a', 'png');
        Storage::disk('local')->put($receipt, png());
        $papers = array_map(fn (string $title): Paper => $binder->papers()->create(['title' => $title, 'receipt' => $receipt]), ['Summer', 'Autumn']);

        foreach ($papers as $paper) {
            Storage::disk('local')->assertExists($receipt);
            patchJson("/archive/binders/{$binder->id}/relations/papers/{$paper->id}", ['title' => $paper->title, 'receipt' => null])->assertRedirect()->assertSessionHasNoErrors();
        }

        Storage::disk('local')->assertMissing($receipt);
    });

    it('checks a file by its own rules, at the upload and again at the save', function () {
        actingAs(user('editor'));
        $binder = binder();
        $large = png().str_repeat('0', 2048);
        uploadToPapersOf($binder, contents: $large)->assertJsonValidationErrorFor('file');

        // The paper's own page takes a larger one.
        $token = token(sent($large));
        postJson("/archive/binders/{$binder->id}/relations/papers", ['title' => 'Summer', 'cover' => $token])->assertJsonValidationErrorFor('cover');
        expect(Paper::query()->count())->toBe(0);
    });

    it('takes none that its own save would refuse', function () {
        $binder = binder();
        $sealed = paper(['title' => 'Sealed']);
        $elsewhere = paper();
        $sealed->binder()->associate($binder)->save();
        actingAs(user('editor'));

        uploadToPapersOf($binder, "&record={$sealed->id}")->assertConflict();
        uploadToPapersOf($binder, "&record={$elsewhere->id}")->assertNotFound();
        uploadToPapersOf($binder, '&action=attach')->assertNotFound();
        uploadToPapersOf($binder, field: 'title')->assertNotFound();
        uploadToPapersOf($binder, field: 'scans')->assertNotFound();
        upload(sent(png()), resource: "binders/{$binder->id}/relations/nothing")->assertNotFound();
        upload(sent(png()), resource: 'binders/0/relations/papers')->assertNotFound();
        switchTo(user('proofreader', 'grace@example.com'));
        uploadToPapersOf($binder)->assertForbidden();
        expect(Storage::disk('local')->allFiles(Uploads::DIRECTORY))->toBe([]);
    });
});
