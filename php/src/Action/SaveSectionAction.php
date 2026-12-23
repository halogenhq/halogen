<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Saves a section's fields alone from its footer, on the edit page. The others keep what the user typed, unsaved. */
final readonly class SaveSectionAction implements Item
{
    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }
}
