<?php

declare(strict_types=1);

namespace Halogen\Console;

use stdClass;

/** @internal */
final class PackageScripts
{
    /**
     * Adds the scripts that a `package.json` lacks, in its own indentation.
     *
     * @param  array<string, string>  $scripts
     */
    public static function add(?string $source, array $scripts): string
    {
        $manifest = $source === null ? (object) ['private' => true, 'type' => 'module'] : json_decode($source, flags: JSON_THROW_ON_ERROR);
        if (! $manifest instanceof stdClass) {
            return (string) $source;
        }
        $held = $manifest->scripts ?? new stdClass;
        $missing = $held instanceof stdClass ? array_diff_key($scripts, (array) $held) : [];
        if ($missing === []) {
            return (string) $source;
        }
        $manifest->scripts = (object) [...(array) $held, ...$missing];
        $json = json_encode($manifest, JSON_THROW_ON_ERROR | JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
        $indent = preg_match('/^\{\R([ \t]+)/', (string) $source, $found) === 1 ? $found[1] : '    ';

        return preg_replace_callback('/^(?: {4})+/m', fn (array $spaces): string => str_repeat($indent, intdiv(strlen($spaces[0]), 4)), $json)."\n";
    }
}
