<?php

declare(strict_types=1);

namespace Halogen\Export;

use Halogen\Support\Csv;

final readonly class Cell
{
    // What a spreadsheet's number holds exactly.
    private const int MAX_DIGITS = 15;

    public function __construct(public string $text, public bool $isNumber = false, private bool $isProtected = true) {}

    /** The text for a format that a spreadsheet reads formulas from, such as CSV. */
    public function safeText(): string
    {
        return $this->isProtected ? Csv::protect($this->text) : $this->text;
    }

    /** The number, unless a spreadsheet would round it, or else the text. */
    public function value(): int|float|string
    {
        return $this->isNumber && is_numeric($this->text) && strlen((string) preg_replace('/\D/', '', $this->text)) <= self::MAX_DIGITS
            ? $this->text + 0
            : $this->text;
    }
}
