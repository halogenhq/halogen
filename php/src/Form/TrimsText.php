<?php

declare(strict_types=1);

namespace Halogen\Form;

use Illuminate\Support\Str;

/** @internal */
trait TrimsText
{
    private ?bool $isTrimmed = null;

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

    private function trimmed(string $text): string
    {
        return $this->isTrimmed ?? FormDefaults::current()->isTrimmed ? Str::trim($text) : $text;
    }
}
