<?php

declare(strict_types=1);

namespace Halogen\I18n;

/** A value of a translated column, with the language that it is in. */
final readonly class Translation
{
    public function __construct(public string $value, public string $locale) {}
}
