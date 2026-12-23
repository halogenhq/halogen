<?php

declare(strict_types=1);

namespace Halogen\Support;

use Illuminate\Container\Attributes\Singleton;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Filesystem\Filesystem;

/**
 * The large JSON files of the package, such as the icons' drawings. `halogen:cache` writes them as PHP, which opcache holds
 * for every request. One that changed since is decoded again.
 *
 * @internal
 */
#[Singleton]
final class JsonFiles
{
    /** @var array<string, array{hash: string, data: array<mixed>}>|null */
    private ?array $cached = null;

    /** @var array<string, array<mixed>> */
    private array $read = [];

    public function __construct(private readonly Application $app, private readonly Filesystem $files) {}

    /** @return array<mixed> */
    public function read(string $path): array
    {
        return $this->read[$path] ??= $this->fromCache($path) ?? self::decode($path);
    }

    /** @param list<string> $paths */
    public function cache(array $paths): void
    {
        $held = [];
        foreach ($paths as $path) {
            $held[$path] = ['hash' => self::hash($path), 'data' => self::decode($path)];
        }
        $this->files->replace($this->path(), '<?php return '.var_export($held, true).';'.PHP_EOL);
        $this->cached = null;
    }

    public function forget(): void
    {
        $this->files->delete($this->path());
        $this->cached = null;
    }

    public function isCached(): bool
    {
        return $this->files->exists($this->path());
    }

    /** @return array<mixed>|null */
    private function fromCache(string $path): ?array
    {
        if ($this->cached === null) {
            /** @var array<string, array{hash: string, data: array<mixed>}> $cached */
            $cached = $this->isCached() ? require $this->path() : [];
            $this->cached = $cached;
        }
        $held = $this->cached[$path] ?? null;

        return $held !== null && $held['hash'] === self::hash($path) ? $held['data'] : null;
    }

    private function path(): string
    {
        return $this->app->bootstrapPath('cache/halogen.php');
    }

    private static function hash(string $path): string
    {
        return (string) hash_file('xxh64', $path);
    }

    /** @return array<mixed> */
    private static function decode(string $path): array
    {
        /** @var array<mixed> */
        return json_decode((string) file_get_contents($path), true, flags: JSON_THROW_ON_ERROR);
    }
}
