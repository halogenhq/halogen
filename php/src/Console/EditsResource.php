<?php

declare(strict_types=1);

namespace Halogen\Console;

use PhpToken;

/**
 * Edits the source of a resource that exists.
 *
 * @internal
 */
trait EditsResource
{
    /** The source with a method after its others. */
    private static function append(string $source, string $method): string
    {
        $end = (int) strrpos($source, '}');

        return rtrim(substr($source, 0, $end))."\n\n{$method}\n".substr($source, $end);
    }

    /** @param class-string $class */
    private static function import(string $source, string $class): string
    {
        return str_contains($source, "use {$class};") ? $source : (string) preg_replace('/^use /m', "use {$class};\nuse ", $source, 1);
    }

    /** @return array{int, int}|null Where the method starts, with what stands above it, and where it ends. */
    private static function find(string $source, string $method): ?array
    {
        $tokens = PhpToken::tokenize($source);
        $at = 0;
        while (! ($tokens[$at]->is(T_FUNCTION) && ($tokens[$at + 2] ?? null)?->is($method) === true)) {
            if (++$at === count($tokens)) {
                return null;
            }
        }
        $start = $at;
        while ($tokens[$start - 1]->is([T_WHITESPACE, T_DOC_COMMENT, T_COMMENT, T_PUBLIC, T_FINAL])) {
            $start--;
        }
        $depth = 0;
        foreach (array_slice($tokens, $at) as $token) {
            $depth += match (true) {
                $token->is(['{', T_CURLY_OPEN, T_DOLLAR_OPEN_CURLY_BRACES]) => 1,
                $token->is('}') => -1,
                default => 0,
            };
            if ($depth === 0 && $token->is('}')) {
                return [$tokens[$start]->pos, $token->pos + 1];
            }
        }

        return null;
    }

    /**
     * The source whose `relationManagers()` lists the manager too, or null where the method is more than a list.
     *
     * @param  class-string  $manager
     */
    private static function listManager(string $source, string $manager): ?string
    {
        $name = class_basename($manager);
        $declared = self::find($source, 'relationManagers');
        if ($declared === null) {
            return self::import(self::append($source, "    public function relationManagers(): array\n    {\n        return [{$name}::class];\n    }"), $manager);
        }
        $method = substr($source, $declared[0], $declared[1] - $declared[0]);
        if (preg_match('/\{\s*return \[([^\[\]]*)\];\s*\}$/D', $method, $list, PREG_OFFSET_CAPTURE) !== 1) {
            return null;
        }
        [$held, $at] = $list[1];
        if (preg_match('/\b'.preg_quote($name, '/').'::class/', $held) === 1) {
            return $source;
        }
        $kept = rtrim($held);
        $space = substr($held, strlen($kept));
        $added = match (true) {
            $kept === '' => "{$name}::class",
            str_ends_with($kept, ',') => $kept.(preg_match('/\n\h*$/', $space) === 1 ? "\n            " : ' ')."{$name}::class,{$space}",
            default => "{$kept}, {$name}::class{$space}",
        };
        $at += $declared[0];

        return self::import(substr($source, 0, $at).$added.substr($source, $at + strlen($held)), $manager);
    }
}
