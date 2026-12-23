<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\I18n\Words;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\EnvironmentIndicator as Schema;
use Illuminate\Support\Str;

/** The badge and the line at the top of the panel that tell its environment from another's. */
final class EnvironmentIndicator
{
    private function __construct(private readonly string $label, private Color|CustomColor $color = Color::Info) {}

    public static function make(string $label): self
    {
        return new self($label);
    }

    /** That of an environment by its name: red for production, amber for staging and blue for any other. */
    public static function of(string $environment): self
    {
        return new self(Str::headline($environment), match ($environment) {
            'production' => Color::Danger,
            'staging' => Color::Warning,
            default => Color::Info,
        });
    }

    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->color, Words::text($this->label));
    }
}
