<?php

declare(strict_types=1);

namespace Halogen\RichContent;

use Halogen\Schema\Absent;
use Halogen\Schema\TextColor as Schema;

/** A color of a rich editor's text color tool. The content stores its name, and shows it by the page's own colors. */
final class TextColor
{
    private ?string $label = null;

    private function __construct(public readonly string $name, private readonly string $light, private readonly string $dark) {}

    /** Takes the CSS colors of the light and of the dark mode, as `TextColor::make('brand', '#b45309', '#fbbf24')` does. */
    public static function make(string $name, string $color, string $darkColor): self
    {
        return new self($name, $color, $darkColor);
    }

    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /** @return list<self> Those that an editor has unless it names its own. */
    public static function defaults(): array
    {
        return [
            new self('red', '#dc2626', '#f87171'),
            new self('orange', '#ea580c', '#fb923c'),
            new self('amber', '#d97706', '#fbbf24'),
            new self('green', '#16a34a', '#4ade80'),
            new self('teal', '#0d9488', '#2dd4bf'),
            new self('blue', '#2563eb', '#60a5fa'),
            new self('violet', '#7c3aed', '#a78bfa'),
            new self('pink', '#db2777', '#f472b6'),
        ];
    }

    /** @internal */
    public function css(): string
    {
        return "light-dark({$this->light}, {$this->dark})";
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->light, $this->dark, $this->name, $this->label ?? Absent::Property);
    }

    /** @internal */
    public function problem(): ?string
    {
        return match (true) {
            preg_match('/^[A-Za-z0-9_-]+$/D', $this->name) !== 1 => "has a text color [{$this->name}], whose name is more than letters, digits, dashes and underscores.",
            preg_match('/^[^;{}<>"\']+$/D', $this->light) !== 1, preg_match('/^[^;{}<>"\']+$/D', $this->dark) !== 1 => "has a text color [{$this->name}] with what is no CSS color.",
            default => null,
        };
    }
}
