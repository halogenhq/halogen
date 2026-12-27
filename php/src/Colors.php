<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Appearance\CssColor;
use Halogen\Appearance\Palette;
use Halogen\Schema\Color;
use InvalidArgumentException;

/**
 * The panel's colors, each of which gives the shades that light and dark mode need:
 *
 *     Colors::make()->primary('#1447e6')->success('oklch(0.6 0.15 150)')
 */
final class Colors
{
    /** @var array<string, string> By the name of the token. */
    private array $colors = [];

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** The main buttons, the links and the selected item. */
    public function primary(string $color): self
    {
        return $this->set('primary', $color);
    }

    public function success(string $color): self
    {
        return $this->set('success', $color);
    }

    public function warning(string $color): self
    {
        return $this->set('warning', $color);
    }

    public function danger(string $color): self
    {
        return $this->set('danger', $color);
    }

    public function info(string $color): self
    {
        return $this->set('info', $color);
    }

    /** What is neutral, such as a badge. The page's background and its text stay. */
    public function gray(string $color): self
    {
        return $this->set('gray', $color);
    }

    /** @param string $name In kebab case, which `new CustomColor($name)` takes wherever a color goes. */
    public function register(string $name, string $color): self
    {
        if (preg_match('/^[a-z0-9]+(-[a-z0-9]+)*$/D', $name) !== 1 || Color::tryFrom($name) !== null) {
            throw new InvalidArgumentException("[{$name}] is no name for a color of your own: give one in kebab case, such as `teal`, that the panel doesn't have.");
        }

        return $this->set("custom-{$name}", $color);
    }

    /** @internal Those of the other replace the same ones here. */
    public function with(?self $other): self
    {
        $colors = clone $this;
        $colors->colors = [...$this->colors, ...$other->colors ?? []];

        return $colors;
    }

    /**
     * @internal
     *
     * @return list<string> The names that `register()` gave.
     */
    public function registered(): array
    {
        return array_values(array_map(fn (string $name): string => substr($name, strlen('custom-')), array_filter(array_keys($this->colors), fn (string $name): bool => str_starts_with($name, 'custom-'))));
    }

    /** @internal */
    public function onlyRegistered(): self
    {
        $colors = clone $this;
        $colors->colors = array_filter($this->colors, fn (string $name): bool => str_starts_with($name, 'custom-'), ARRAY_FILTER_USE_KEY);

        return $colors;
    }

    /**
     * @internal
     *
     * @return array{list<string>, list<string>} The declarations of light mode, and those of dark mode.
     */
    public function declarations(): array
    {
        $light = $dark = [];
        foreach ($this->colors as $name => $color) {
            $palette = Palette::of($color);
            array_push($light, ...$palette?->declarations($name, isDark: false) ?? []);
            array_push($dark, ...$palette?->declarations($name, isDark: true) ?? []);
        }

        return [$light, $dark];
    }

    private function set(string $token, string $color): self
    {
        if (CssColor::parse($color) === null) {
            throw new InvalidArgumentException("[{$color}] is no color for the panel: give an opaque one, such as `#1447e6`, `royalblue`, `rgb(20 71 230)` or `oklch(0.505 0.2 268)`.");
        }
        $this->colors[$token] = $color;

        return $this;
    }
}
