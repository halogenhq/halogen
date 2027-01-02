<?php

declare(strict_types=1);

use Halogen\Tests\DepotTestCase;
use Illuminate\Console\Scheduling\Event;
use Illuminate\Console\Scheduling\Schedule;
use Illuminate\Database\Events\QueryExecuted;
use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Storage;
use Mockery\MockInterface;

use function Pest\Laravel\travel;

uses(DepotTestCase::class);

function receipt(): void
{
    DB::table('halogen_import_rows')->insert(['import_id' => 'old', 'line' => 1, 'created_at' => now()]);
}

/** @return list<string> The expression of each prune that the schedule runs. */
function prunes(Schedule $schedule): array
{
    return array_values(array_map(fn (Event $task): string => $task->expression, array_filter($schedule->events(), fn (Event $task): bool => str_contains($task->command ?? '', 'halogen:prune') && $task->filtersPass(app()))));
}

it('runs every hour on the schedule, on one server', function () {
    $schedule = app(Schedule::class);

    expect(prunes($schedule))->toBe(['0 * * * *'])->and($schedule->events()[0]->onOneServer)->toBeTrue();
});

it('leaves the schedule to an application that prunes at its own time', function () {
    $schedule = app(Schedule::class);
    $schedule->command('halogen:prune')->daily();

    expect(prunes($schedule))->toBe(['0 0 * * *']);
});

it('runs one at a time', function () {
    receipt();
    travel(30)->days();
    $running = Cache::lock('framework'.DIRECTORY_SEPARATOR.'command-halogen:prune', 60);
    $running->get();
    expect(Artisan::call('halogen:prune'))->toBe(0)->and(Artisan::output())->toContain('already running')
        ->and(DB::table('halogen_import_rows')->count())->toBe(1);

    $running->release();
    expect(Artisan::call('halogen:prune'))->toBe(0)->and(DB::table('halogen_import_rows')->count())->toBe(0);
});

it('cleans the rest up while a disk is down', function () {
    receipt();
    travel(30)->days();
    Storage::set('local', Mockery::mock(FilesystemAdapter::class, fn (MockInterface $disk) => $disk->shouldReceive('allFiles')->andThrow(new RuntimeException('The disk is down.'))));

    expect(Artisan::call('halogen:prune'))->toBe(1)->and(Artisan::output())->toContain('uploads on the disk [local]')
        ->and(DB::table('halogen_import_rows')->count())->toBe(0);
});

it('fails where a disk keeps what it was told to delete', function () {
    Storage::set('local', Mockery::mock(FilesystemAdapter::class, fn (MockInterface $disk) => $disk->shouldReceive(['allFiles' => ['halogen-files/old'], 'lastModified' => 0, 'delete' => false])));

    expect(Artisan::call('halogen:prune'))->toBe(1);
});

it("keeps an import's files until its receipts are gone", function () {
    depot();
    export(['format' => 'xlsx', 'query' => 'search=nothing'])->assertRedirect();
    $files = Storage::disk('local')->allFiles();
    expect($files)->toHaveCount(1);
    touch(Storage::disk('local')->path($files[0]), now()->subDays(30)->getTimestamp());
    $database = new class
    {
        public bool $isDown = true;
    };
    DB::listen(function (QueryExecuted $query) use ($database): void {
        if ($database->isDown && str_contains($query->sql, 'halogen_import_rows') && str_starts_with($query->sql, 'delete')) {
            throw new RuntimeException('The database is down.');
        }
    });
    expect(Artisan::call('halogen:prune'))->toBe(1)->and(Storage::disk('local')->allFiles())->toBe($files);

    $database->isDown = false;
    expect(Artisan::call('halogen:prune'))->toBe(0)->and(Storage::disk('local')->allFiles())->toBe([]);
});
