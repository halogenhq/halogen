<?php

declare(strict_types=1);

namespace Halogen\Http;

/**
 * What Vite built, as its manifest names it.
 *
 * @phpstan-type Chunk array{file: string, isEntry?: bool, imports?: list<string>, dynamicImports?: list<string>}
 *
 * @internal
 */
final readonly class Manifest
{
    /** @param array<string, Chunk> $chunks */
    private function __construct(private array $chunks) {}

    public static function read(string $path): self
    {
        /** @var array<string, Chunk> $chunks */
        $chunks = json_decode((string) file_get_contents($path), true, flags: JSON_THROW_ON_ERROR);

        return new self($chunks);
    }

    /** @return Chunk|null The entry whose file is the one named. */
    public function entry(string $file): ?array
    {
        return array_find($this->chunks, fn (array $chunk): bool => ($chunk['isEntry'] ?? false) && $chunk['file'] === $file);
    }

    /** @return Chunk|null */
    public function chunk(string $key): ?array
    {
        return $this->chunks[$key] ?? null;
    }

    /**
     * @param  Chunk  $chunk
     * @param  list<string>  $files
     * @return list<string> The files, with those of each chunk that it imports, directly or through another.
     */
    public function withImports(array $chunk, array $files = [], bool $isDynamic = false): array
    {
        foreach ([...$chunk['imports'] ?? [], ...$isDynamic ? $chunk['dynamicImports'] ?? [] : []] as $key) {
            $imported = $this->chunks[$key] ?? null;
            // An entry loads at its versioned URL.
            if ($imported !== null && ! ($imported['isEntry'] ?? false) && ! in_array($imported['file'], $files, true)) {
                $files = $this->withImports($imported, [...$files, $imported['file']], $isDynamic);
            }
        }

        return $files;
    }
}
