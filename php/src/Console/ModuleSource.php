<?php

declare(strict_types=1);

namespace Halogen\Console;

use Illuminate\Support\Str;

/**
 * The JavaScript of the host's module, as a generator edits it.
 *
 * @internal
 */
final class ModuleSource
{
    private const string REGISTRY = "from '@halogenhq/core/registry';";

    /** Adds the call at the end, and its function to the registry's import. */
    public static function register(string $source, string $function, string $call): string
    {
        $lines = explode("\n", rtrim($source));
        $registry = array_find_key($lines, fn (string $line): bool => str_starts_with($line, 'import ') && str_ends_with($line, self::REGISTRY));
        $names = $registry === null ? [] : array_filter(array_map(trim(...), explode(',', Str::betweenFirst($lines[$registry], '{', '}'))));
        $names = array_unique([...$names, $function]);
        sort($names);
        $import = 'import { '.implode(', ', $names).' } '.self::REGISTRY;
        if ($registry === null) {
            array_splice($lines, self::importsEnd($lines), 0, [$import]);
        } else {
            $lines[$registry] = $import;
        }
        $end = self::importsEnd($lines);
        if (($lines[$end] ?? null) !== '') {
            array_splice($lines, $end, 0, ['']);
        }

        return implode("\n", [...$lines, $call])."\n";
    }

    /** @return list<string> The npm packages that it imports. */
    public static function packages(string $source): array
    {
        preg_match_all('/^import .* from [\'"](?!\.|node:)((?:@[^\/\'"]+\/)?[^\/\'"]+)/m', $source, $found);

        return $found[1];
    }

    /** @param array<int, string> $lines */
    private static function importsEnd(array $lines): int
    {
        $last = array_find_key(array_reverse($lines, true), fn (string $line): bool => str_starts_with($line, 'import '));

        // After the comment that a new module starts with.
        return $last !== null ? $last + 1 : array_find_key($lines, fn (string $line): bool => ! str_starts_with($line, '//')) ?? count($lines);
    }
}
