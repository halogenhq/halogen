<?php

declare(strict_types=1);

namespace Halogen;

use Illuminate\Contracts\Foundation\Application;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Support\Str;
use ReflectionClass;
use Symfony\Component\Finder\Finder;

/**
 * The resources and the pages in the directories that a panel's `discover()` names, which `halogen:cache` keeps.
 *
 * @internal
 */
final readonly class Discovery
{
    public function __construct(private Application $app, private Filesystem $files) {}

    /**
     * @param  list<string>  $directories
     * @return list<class-string<PanelPage|Resource<*>>>
     */
    public function in(array $directories): array
    {
        if ($directories === []) {
            return [];
        }
        // A command reads the files, since `optimize` caches the routes before it refreshes this cache.
        $cached = $this->app->runningInConsole() || ! $this->files->exists($this->path()) ? [] : $this->files->getRequire($this->path());
        assert(is_array($cached));
        /** @var array<string, list<class-string<PanelPage|Resource<*>>>> $cached */
        $found = array_map(fn (string $directory): array => $cached[$this->relative($directory)] ?? $this->scan($directory), $directories);

        return array_values(array_unique(array_merge(...$found)));
    }

    /** @param list<string> $directories */
    public function cache(array $directories): void
    {
        $found = [];
        foreach ($directories as $directory) {
            // A release may run from another path than the one that built it.
            $found[$this->relative($directory)] = $this->scan($directory);
        }
        $this->files->replace($this->path(), '<?php return '.var_export($found, true).';'.PHP_EOL);
    }

    public function forget(): void
    {
        $this->files->delete($this->path());
    }

    /** @return list<class-string<PanelPage|Resource<*>>> */
    private function scan(string $directory): array
    {
        if (! is_dir($directory)) {
            return [];
        }
        $found = [];
        // By name, since the sidebar follows this order, and each file system has its own.
        foreach (Finder::create()->files()->in($directory)->name('*.php')->sortByName() as $file) {
            $class = $this->namespaceOf($directory).str_replace('/', '\\', substr(str_replace(DIRECTORY_SEPARATOR, '/', $file->getRelativePathname()), 0, -4));
            if ((is_subclass_of($class, Resource::class) || is_subclass_of($class, PanelPage::class)) && (new ReflectionClass($class))->isInstantiable()) {
                $found[] = $class;
            }
        }

        return $found;
    }

    /** As Laravel names the listeners that it discovers: the application's own directory has its namespace, and any other the directory's name. */
    private function namespaceOf(string $directory): string
    {
        $names = array_map(ucfirst(...), array_values(array_filter(explode('/', $this->relative($directory)))));
        $isOfApplication = ($names[0] ?? '') === ucfirst(basename($this->app->path()));

        return ($isOfApplication ? $this->app->getNamespace() : '').implode('', array_map(fn (string $name): string => "{$name}\\", $isOfApplication ? array_slice($names, 1) : $names));
    }

    private function relative(string $directory): string
    {
        return trim(Str::chopStart(str_replace(DIRECTORY_SEPARATOR, '/', $directory), str_replace(DIRECTORY_SEPARATOR, '/', $this->app->basePath()).'/'), '/');
    }

    private function path(): string
    {
        return $this->app->bootstrapPath('cache/halogen-discovered.php');
    }
}
