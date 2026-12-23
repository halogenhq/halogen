<?php

declare(strict_types=1);

namespace Halogen\Form;

use Illuminate\Support\Str;

/** @internal */
trait TrimsText
{
    private ?bool $isTrimmed = null;

    /** @var list<string> */
    private array $stripped = [];

    /** Drops the space around the text, where the panel's form defaults keep it. */
    public function trim(): static
    {
        $this->isTrimmed = true;

        return $this;
    }

    /** Keeps the space around the text, which every text field but a password drops. */
    public function withoutTrim(): static
    {
        $this->isTrimmed = false;

        return $this;
    }

    /** Drops each of these from the text before the rules read it, such as the separators of a number. */
    public function stripCharacters(string $character, string ...$others): static
    {
        $this->stripped = [...$this->stripped, $character, ...array_values($others)];

        return $this;
    }

    private function cleaned(string $text): string
    {
        $text = str_replace($this->stripped, '', $text);

        return $this->isTrimmed ?? FormDefaults::current()->isTrimmed ? Str::trim($text) : $text;
    }
}
