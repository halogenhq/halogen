<?php

declare(strict_types=1);

namespace Halogen\Imports;

/**
 * What the cells of a row's sensitive columns hold, which the reason that the row failed leaves out.
 *
 * @internal
 */
final class SensitiveTexts
{
    private const string MARK = '•••';

    /** @var list<string> */
    private array $texts = [];

    public function add(string ...$texts): void
    {
        array_push($this->texts, ...array_values(array_filter($texts, fn (string $text): bool => $text !== '')));
    }

    // Any message may quote a cell, a host's own included, so this reads the words and not their source.
    public function conceal(string $reason): string
    {
        // A text may hold a shorter one.
        usort($this->texts, fn (string $one, string $other): int => strlen($other) <=> strlen($one));
        foreach ($this->texts as $text) {
            $reason = self::without($reason, $text);
        }

        return $reason;
    }

    // The 1 of 10 is no quote of a cell that holds 1.
    private static function without(string $reason, string $text): string
    {
        $concealed = '';
        $kept = $from = 0;
        while (($start = strpos($reason, $text, $from)) !== false) {
            $from = $start + strlen($text);
            if (! ctype_alnum($start === 0 ? '' : $reason[$start - 1]) && ! ctype_alnum($reason[$from] ?? '')) {
                $concealed .= substr($reason, $kept, $start - $kept).self::MARK;
                $kept = $from;
            }
        }

        return $concealed.substr($reason, $kept);
    }
}
