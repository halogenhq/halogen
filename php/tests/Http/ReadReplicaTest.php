<?php

declare(strict_types=1);

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Admin\PostResource;
use Halogen\Tests\PanelTestCase;
use Illuminate\Foundation\Http\Middleware\PreventStaleDatabaseReads;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\freezeSecond;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\travel;

uses(PanelTestCase::class);

// The admin panel whose window is longer, beside the one with the framework's own.
final class PatientPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('patient')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([PostResource::class])
            ->middleware([PreventStaleDatabaseReads::for(60)]);
    }
}

/** A copy of the database as it stands, which gets no later write and answers the reads. */
function lags(): void
{
    $file = (string) tempnam(sys_get_temp_dir(), 'replica');
    DB::statement('vacuum into ?', [$file]);
    DB::connection()->setReadPdo(new PDO("sqlite:{$file}"));
    unlink($file);
}

/** @return array{mixed, mixed} the title and the version that a request of its own reads */
function reads(string $url): array
{
    // A web server forgets the connection's writes between two requests.
    DB::connection()->forgetRecordModificationState();
    $record = wire(pageOf(get($url)->assertOk())->props ?? null);

    return [data_get($record, 'record.title'), data_get($record, 'record.$version')];
}

it('shows a save to its session while the replica lags', function (string $panel, int $window) {
    app()->register(PatientPanelProvider::class);
    Route::getRoutes()->refreshNameLookups();
    freezeSecond();
    $ada = user('admin');
    $post = article();
    actingAs($ada);
    $edit = "/{$panel}/posts/{$post->id}/edit";
    lags();
    [$title, $version] = reads($edit);
    expect($title)->toBe('Rust in production');

    from($edit)->patch("/{$panel}/posts/{$post->id}", ['title' => 'Rust at work', 'author_id' => $post->author_id], ['X-Inertia' => 'true', 'If-Match' => $version])->assertRedirect($edit);
    travel($window)->seconds();
    [$title, $saved] = reads($edit);
    expect($title)->toBe('Rust at work')->and($saved)->not->toBe($version);
    $session = Session::all();

    Session::flush();
    actingAs($ada);
    expect(reads($edit))->toBe(['Rust in production', $version]);

    Session::flush();
    Session::put($session);
    travel(1)->seconds();
    expect(reads($edit))->toBe(['Rust in production', $version]);
})->with(['the window of the framework' => ['admin', 2], 'a longer one of the panel' => ['patient', 60]])
    ->skip(fn (): bool => DB::getDriverName() !== 'sqlite', 'The replica is a copy of a SQLite database.');
