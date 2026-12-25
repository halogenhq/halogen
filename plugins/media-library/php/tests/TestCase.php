<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\MediaLibrary\MediaLibraryServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Laravel\Mcp\Server\McpServiceProvider;
use Laravel\Sanctum\SanctumServiceProvider;
use Orchestra\Testbench\Attributes\WithMigration;
use Orchestra\Testbench\TestCase as Testbench;
use Spatie\MediaLibrary\MediaCollections\Models\Media;
use Spatie\MediaLibrary\MediaLibraryServiceProvider as SpatieServiceProvider;

#[WithMigration('laravel', 'notifications')]
abstract class TestCase extends Testbench
{
    use InteractsWithPanels, RefreshDatabase;

    protected function setUp(): void
    {
        parent::setUp();
        Meetup::$isBroken = false;
        Storage::fake('public');
        Storage::fake('local');
        // A fake disk signs URLs, and this one signs none.
        Storage::fake('vault');
        Storage::set('vault', Storage::build(['driver' => 'local', 'root' => Storage::disk('vault')->path('')]));
    }

    /**
     * @param  Application  $app
     * @return list<class-string<ServiceProvider>>
     */
    protected function getPackageProviders($app): array
    {
        return [
            InertiaServiceProvider::class,
            HalogenServiceProvider::class,
            SanctumServiceProvider::class,
            McpServiceProvider::class,
            SpatieServiceProvider::class,
            MediaLibraryServiceProvider::class,
            AdminPanelProvider::class,
        ];
    }

    protected function defineDatabaseMigrations(): void
    {
        foreach (['migrations', 'ai'] as $directory) {
            $this->loadMigrationsFrom(__DIR__."/../../../vendor/halogen/halogen/database/{$directory}");
        }
        $this->loadMigrationsFrom(__DIR__.'/migrations');
    }

    /** @param Application $app */
    protected function defineEnvironment($app): void
    {
        $config = $app->make('config');
        $config->set('auth.providers.users.model', Member::class);
        $config->set('cache.default', 'array');
        $config->set('filesystems.disks.vault', ['driver' => 'local', 'root' => storage_path('framework/testing/disks/vault')]);
    }

    protected function photo(Meetup $meetup, string $name, string $collection = 'photos'): Media
    {
        return $meetup->addMedia(UploadedFile::fake()->image("{$name}.png", 40, 30))->usingName($name)->toMediaCollection($collection);
    }

    /** A file whose type the server reads from what it holds, as a fake one's isn't. */
    protected function file(string $name, string $contents): UploadedFile
    {
        $path = (string) tempnam(sys_get_temp_dir(), 'media');
        file_put_contents($path, $contents);
        $this->beforeApplicationDestroyed(function () use ($path): void {
            unlink($path);
        });

        return new UploadedFile($path, $name, test: true);
    }

    /** The token of a file that the signed-in user uploads for the field. */
    protected function upload(string $field, UploadedFile $file): string
    {
        return (string) $this->post("/admin/uploads?resource=meetups&field={$field}", ['file' => $file], ['Accept' => 'application/json'])->assertOk()->json('token');
    }

    /** @return list<string> The names of the collection's media, in their order. */
    protected function names(Meetup $meetup, string $collection = 'photos'): array
    {
        return array_values($meetup->fresh()?->getMedia($collection)->pluck('name')->all() ?? []);
    }

    /**
     * @param  array<string, mixed>  $changes
     * @return array<string, mixed> As the form sends a media that it keeps.
     */
    protected function kept(Media $media, array $changes = []): array
    {
        return ['uuid' => $media->uuid, 'name' => $media->name, ...$changes];
    }
}
