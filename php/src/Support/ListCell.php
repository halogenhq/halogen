<?php

declare(strict_types=1);

namespace Halogen\Support;

/**
 * A list in one cell of a file, as an export writes it and an import reads it. `conformance/vectors/list-cells.json` has the
 * cases.
 */
final class ListCell
{
    /**
     * Whether a cell holds the value's items between separators. Lists of lists, such as a key-value field's pairs in order,
     * are JSON.
     *
     * @internal
     *
     * @phpstan-assert-if-true list<mixed> $value
     */
    public static function isJoined(mixed $value): bool
    {
        return is_array($value) && array_is_list($value) && ! array_any($value, fn (mixed $item): bool => is_array($item));
    }

    /**
     * @internal
     *
     * @param  list<string>  $items
     */
    public static function join(array $items, string $separator): string
    {
        // An import trims its items, so a comma alone splits one too where the separator is a comma and a space.
        $mark = trim($separator) === '' ? $separator : trim($separator);

        return implode($separator, array_map(
            fn (string $item): string => str_starts_with($item, '"') || $mark !== '' && str_contains($item, $mark) ? '"'.str_replace('"', '""', $item).'"' : $item,
            $items,
        ));
    }

    /**
     * The items of a cell, without the blank ones. An empty separator is a comma.
     *
     * @return list<string>
     */
    public static function split(string $cell, string $separator): array
    {
        $separator = $separator === '' ? ',' : $separator;
        $end = preg_quote($separator, '~');
        $items = [];
        $rest = trim($cell);
        while ($rest !== '') {
            // An item in quotes ends at a separator or at the cell's end. Any other quote is text.
            if (preg_match('~^"((?:[^"]++|"")*+)"(?:'.$end.'|\s*+(?:'.$end.'|$))~D', $rest, $quoted) === 1) {
                $item = str_replace('""', '"', $quoted[1]);
                $rest = substr($rest, strlen($quoted[0]));
            } else {
                [$item, $rest] = [...explode($separator, $rest, 2), ''];
            }
            $item = trim($item);
            if ($item !== '') {
                $items[] = $item;
            }
            $rest = trim($rest);
        }

        return $items;
    }
}
