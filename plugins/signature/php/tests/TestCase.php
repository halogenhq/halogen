<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Closure;
use Halogen\HalogenServiceProvider;
use Halogen\Signature\SignatureServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Laravel\Mcp\Server\McpServiceProvider;
use Laravel\Sanctum\SanctumServiceProvider;
use Orchestra\Testbench\Attributes\WithMigration;
use Orchestra\Testbench\TestCase as Testbench;

#[WithMigration('laravel', 'notifications')]
abstract class TestCase extends Testbench
{
    use InteractsWithPanels, RefreshDatabase;

    protected function setUp(): void
    {
        parent::setUp();
        // `Storage::fake()` signs no URL that the application serves.
        File::cleanDirectory(config()->string('filesystems.disks.local.root'));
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
            SignatureServiceProvider::class,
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
        $config->set('filesystems.disks.local', ['driver' => 'local', 'root' => storage_path('framework/testing/signatures'), 'serve' => true]);
    }

    /**
     * The README's table, for records whose keys are of the kind.
     *
     * @param  'morphs'|'uuidMorphs'|'ulidMorphs'  $morphs
     * @return Closure(Blueprint): void
     */
    public static function table(string $morphs): Closure
    {
        return function (Blueprint $table) use ($morphs): void {
            $table->id();
            $table->{$morphs}('record');
            $table->string('name');
            $table->string('signer');
            $table->string('method');
            $table->text('statement')->nullable();
            $table->string('disk');
            $table->string('path');
            $table->string('collected_by')->nullable();
            $table->timestamp('signed_at');
            $table->unique(['record_type', 'record_id', 'name']);
        };
    }

    /**
     * As the element sends an accepted signature, whose picture the signed-in user uploaded.
     *
     * @return array{signer: string, method: string, upload: string}
     */
    protected function signature(string $signer, string $target = 'resource=deliveries', string $method = 'drawn'): array
    {
        $token = $this->post("/admin/uploads?{$target}&field=receipt", ['file' => UploadedFile::fake()->image('signature.png', 40, 20)], ['Accept' => 'application/json'])->assertOk()->json('token');

        return ['signer' => $signer, 'method' => $method, 'upload' => (string) $token];
    }

    /** @return list<string> */
    protected function pictures(): array
    {
        return array_values(Storage::disk('local')->allFiles('signatures'));
    }
}
