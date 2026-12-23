<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Brick\Math\BigDecimal;

/**
 * What the database answers of one group of rows.
 *
 * @internal
 */
final readonly class Part
{
    /** @param BigDecimal|null $amount The rows' sum, their least or their most, and null where none of them has a value. */
    public function __construct(public ?BigDecimal $amount, public int $count) {}

    public static function read(mixed $amount, mixed $count): self
    {
        $text = match (true) {
            is_int($amount), is_string($amount) => (string) $amount,
            // A cast to a string rounds to 14 digits.
            is_float($amount) => json_encode($amount, JSON_THROW_ON_ERROR),
            default => null,
        };

        return new self($text === null ? null : BigDecimal::of($text), is_numeric($count) ? (int) $count : 0);
    }
}
