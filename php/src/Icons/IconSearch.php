<?php

declare(strict_types=1);

namespace Halogen\Icons;

/** @internal */
final class IconSearch
{
    /**
     * @param  list<string>  $icons  In the order that the picker offers them.
     * @return list<string>
     */
    public static function find(array $icons, string $search): array
    {
        $words = preg_split('/[\s-]+/u', mb_strtolower($search), flags: PREG_SPLIT_NO_EMPTY) ?: [];
        if ($words === []) {
            return $icons;
        }

        $ranks = [[], [], [], []];
        foreach ($icons as $icon) {
            $name = str_starts_with($icon, 'custom:') ? substr($icon, strlen('custom:')) : $icon;
            if (array_all($words, fn (string $word): bool => str_contains($name, $word))) {
                $ranks[self::rank($name, $words)][] = $icon;
            }
        }

        return array_merge(...$ranks);
    }

    /** @param list<string> $words */
    private static function rank(string $name, array $words): int
    {
        $search = implode('-', $words);

        return match (true) {
            $name === $search => 0,
            str_starts_with($name, $search) => 1,
            array_all($words, fn (string $word): bool => str_contains("-{$name}", "-{$word}")) => 2,
            default => 3,
        };
    }
}
