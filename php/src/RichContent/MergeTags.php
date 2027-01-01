<?php

declare(strict_types=1);

namespace Halogen\RichContent;

use Closure;
use RuntimeException;

/** The merge tags of plain text, which a text input writes as `{{ name }}`. */
final class MergeTags
{
    // As conformance/vectors/merge-tags.json has it. It never backtracks, which PCRE gives up on in a long text.
    private const string TAG = '/\{\{ *+([^{} ]++(?: ++[^{} ]++)*+) *+\}\}/';

    /**
     * Gives each merge tag its value, which goes in as it is: nothing is escaped. `null` leaves the tag as it was written.
     *
     *     MergeTags::fill($issue->subject, fn (string $tag): ?string => $values[$tag] ?? null)
     *
     * @param  Closure(string): (string|null)  $value
     */
    public static function fill(string $text, Closure $value): string
    {
        return preg_replace_callback(self::TAG, static fn (array $tag): string => $value($tag[1]) ?? $tag[0], $text) ?? throw new RuntimeException(preg_last_error_msg());
    }

    /**
     * @internal
     *
     * @param  list<string>  $names
     */
    public static function firstUnknown(string $text, array $names): ?string
    {
        preg_match_all(self::TAG, $text, $tags);

        return array_values(array_diff($tags[1], $names))[0] ?? null;
    }
}
