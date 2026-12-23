<?php

declare(strict_types=1);

namespace Halogen\Files;

use Closure;

/**
 * A field whose value names files: each one that the record holds by its path, and each new one by its upload's token.
 *
 * @internal
 */
interface HoldsFiles
{
    public bool $keepsFilesOfDeletedRecord { get; }

    public function storage(): FileStorage;

    public function directoryOfFiles(): string;

    /** Whether the user may add one. */
    public function takesFiles(): bool;

    /**
     * The rules of each file, by its content.
     *
     * @return list<string|Closure>
     */
    public function fileRules(): array;

    /** What the application names a file whose name on the user's computer was this one, or null for a random name. */
    public function nameFor(string $name): ?string;

    /** @return list<string> */
    public function filesIn(mixed $value): array;

    /**
     * The value with each file at its path. It loses a file that has none.
     *
     * @param  array<string>  $paths  By what the value names each file.
     */
    public function withFiles(mixed $value, array $paths): mixed;
}
