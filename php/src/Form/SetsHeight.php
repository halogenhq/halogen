<?php

declare(strict_types=1);

namespace Halogen\Form;

/** @internal */
trait SetsHeight
{
    private ?string $minHeight = null;

    private ?string $maxHeight = null;

    /** The editor's least height, a CSS length such as `16rem`. */
    public function minHeight(string $length): static
    {
        $this->minHeight = $length;

        return $this;
    }

    /** The height past which the text scrolls, a CSS length such as `40rem`. */
    public function maxHeight(string $length): static
    {
        $this->maxHeight = $length;

        return $this;
    }

    /** @return array<string, bool> */
    private function heightProblems(): array
    {
        return ['has a height that is no CSS length, such as `16rem`.' => array_any(
            [$this->minHeight, $this->maxHeight],
            fn (?string $length): bool => $length !== null && preg_match('/^[^;{}<>]*[^\s;{}<>][^;{}<>]*$/D', $length) !== 1,
        )];
    }
}
