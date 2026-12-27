<?php

declare(strict_types=1);

namespace Halogen\Tests\Console;

use Halogen\HalogenServiceProvider;
use Halogen\Panel;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Testing\InteractsWithPanels;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\RefreshesDatabase;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Support\Composer;
use Illuminate\Support\Str;
use Illuminate\Testing\PendingCommand;
use Inertia\ServiceProvider;
use Orchestra\Testbench\TestCase;
use RuntimeException;

use function Orchestra\Testbench\default_skeleton_path;
use function Pest\Laravel\artisan;

/** Testbench's skeleton in a directory of its own, which the generators write to and whose classes load from it. */
abstract class ScratchTestCase extends TestCase
{
    use InteractsWithPanels, RefreshesDatabase;

    private static ?string $scratch = null;

    public static function applicationBasePath(): string
    {
        return self::$scratch ?? throw new RuntimeException('The scratch application has no directory yet.');
    }

    public static function setUpBeforeClass(): void
    {
        parent::setUpBeforeClass();
        spl_autoload_register(function (string $class): void {
            $path = self::$scratch === null || ! str_starts_with($class, 'App\\') ? null : self::$scratch.'/app/'.str_replace('\\', '/', substr($class, 4)).'.php';
            if ($path !== null && is_file($path)) {
                require $path;
            }
        });
    }

    /** @param array<string, mixed> $parameters */
    public static function command(string $command, array $parameters = []): PendingCommand
    {
        $pending = artisan($command, $parameters);
        assert($pending instanceof PendingCommand);

        return $pending;
    }

    /** The code of a file that a generator wrote, without the length of each text, which SQLite's columns don't tell. */
    public static function source(string $path): string
    {
        return str_replace('->maxLength(255)', '', (new Filesystem)->get(app_path($path)));
    }

    /**
     * A class that a generator wrote.
     *
     * @template T of object
     *
     * @param  class-string<T>  $of
     * @return class-string<T>
     */
    public static function written(string $class, string $of): string
    {
        assert(is_subclass_of($class, $of));

        return $class;
    }

    /** Gives the application a model of its own, whose classes no other test has loaded. */
    public static function model(string $name, string $table, string $methods = ''): void
    {
        (new Filesystem)->put(app_path("Models/{$name}.php"), "<?php\n\nnamespace App\Models;\n\nclass {$name} extends \Illuminate\Database\Eloquent\Model\n{\n    public \$timestamps = false;\n\n    protected \$table = '{$table}';\n\n{$methods}}\n");
    }

    /**
     * Gives the application a panel with a generated resource of each model.
     *
     * @param  class-string<Model>  ...$models
     */
    public static function panelOf(string $id, string ...$models): void
    {
        $resources = [];
        foreach ($models as $model) {
            self::command('make:halogen-resource', ['model' => class_basename($model), '--panel' => $id, '--no-interaction' => true])->assertSuccessful();
            $resources[] = self::written('App\\'.Str::studly($id).'\\'.class_basename($model).'Resource', Resource::class);
        }
        app(Panels::class)->add(Panel::make($id)->renderer(PlainRenderer::class)->accessFor('open')->resources($resources)->definition());
    }

    protected function setUp(): void
    {
        $files = new Filesystem;
        $skeleton = default_skeleton_path();
        self::$scratch = sys_get_temp_dir().'/halogen-scratch-'.bin2hex(random_bytes(6));
        foreach (glob($skeleton.'/*', GLOB_ONLYDIR) ?: [] as $directory) {
            // A link is to the package's own, which a copy would follow. The other processes write to these two as they run.
            if (! is_link($directory) && ! in_array(basename($directory), ['bootstrap', 'storage'], true)) {
                $files->copyDirectory($directory, self::$scratch.'/'.basename($directory));
            }
        }
        foreach (['bootstrap/cache', 'storage/app/public', 'storage/app/private', 'storage/framework/cache/data', 'storage/framework/sessions', 'storage/framework/testing', 'storage/framework/views', 'storage/logs'] as $directory) {
            $files->ensureDirectoryExists(self::$scratch.'/'.$directory);
        }
        foreach ($files->files($skeleton.'/bootstrap', hidden: true) as $file) {
            $files->copy($file->getPathname(), self::$scratch.'/bootstrap/'.$file->getFilename());
        }
        $files->copy($skeleton.'/composer.json', self::$scratch.'/composer.json');
        (new Composer($files, self::$scratch))->modify(fn (array $composer): array => [...$composer, 'require-dev' => ['larastan/larastan' => '^3.0']]);
        $files->link(dirname(__DIR__, 2).'/vendor', self::$scratch.'/vendor');
        $files->copyDirectory(dirname(__DIR__).'/Fixtures/Scratch/Models', self::$scratch.'/app/Models');
        parent::setUp();
    }

    protected function tearDown(): void
    {
        parent::tearDown();
        (new Filesystem)->deleteDirectory((string) self::$scratch);
    }

    protected function defineEnvironment($app): void
    {
        config([
            'app.key' => 'base64:'.base64_encode(str_repeat('k', 32)),
            'app.url' => 'http://localhost:8000',
            'auth.providers.users.model' => 'App\Models\User',
        ]);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class];
    }

    protected function migrations(): array
    {
        return [dirname(__DIR__).'/Fixtures/Scratch/migrations'];
    }
}
