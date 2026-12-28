<?php

declare(strict_types=1);

use Halogen\Tests\DepotTestCase;
use Illuminate\Database\Events\QueryExecuted;
use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Storage;
use Mockery\MockInterface;

use function Pest\Laravel\travel;

uses(DepotTestCase::class);

function receipt(): void
{
    DB::table('halogen_import_rows')->insert(['import_id' => 'old', 'line' => 1, 'created_at' => now()]);
}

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
