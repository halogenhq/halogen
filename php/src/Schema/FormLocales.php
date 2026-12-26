<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FormLocales extends WireObject
{
    /** @param  list<ContentLocale>  $available */
    public function __construct(
        public array $available,
        public string $active,
    ) {}
}
