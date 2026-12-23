<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\PanelDefinition;

/**
 * What a panel's forms give their fields, which a field's own setters override. Without it a text field trims its value, a
 * picker shows its seconds, and a field waits for the submit to be validated.
 */
final class FormDefaults
{
    /** @internal */
    public private(set) bool $isTrimmed = true;

    /** @internal */
    public private(set) bool $hasSeconds = true;

    /** @internal */
    public private(set) bool $isLivelyValidated = false;

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** @internal */
    public static function current(): self
    {
        $panel = app()->bound(PanelDefinition::class) ? app(PanelDefinition::class) : null;

        return $panel->formDefaults ?? new self;
    }

    /** Keeps the space around the text of each field that has no `trim()`. */
    public function withoutTrim(): self
    {
        $this->isTrimmed = false;

        return $this;
    }

    /** Leaves the seconds out of each picker that has no `seconds()`. */
    public function withoutSeconds(): self
    {
        $this->hasSeconds = false;

        return $this;
    }

    /** Validates each field on the server once the user leaves it, unless it has `withoutLiveValidation()`. */
    public function liveValidation(): self
    {
        $this->isLivelyValidated = true;

        return $this;
    }
}
