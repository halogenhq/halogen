<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Http\PackageFiles;
use Halogen\Schema\Density;
use InvalidArgumentException;

/**
 * A theme that a package ships: a stylesheet of the design tokens and of rules on the `data-halogen-*` hooks, with its fonts
 * and images, which a panel lays over its own with `themePreset()`:
 *
 *     Theme::make('soft-theme', contract: 3, directory: __DIR__.'/../dist')->colors(Colors::make()->primary('#7c3aed'))
 */
final class Theme
{
    /** The version of the theme contract that this Halogen draws. */
    public const int CONTRACT = 3;

    /** @internal */
    public const string STYLESHEET = 'theme.css';

    /** @internal */
    public private(set) ?Density $density = null;

    /** @internal */
    public private(set) ?Colors $colors = null;

    private function __construct(public readonly string $id, public readonly int $contract, public readonly string $directory) {}

    /**
     * @param  string  $id  In kebab case, outside Halogen's `halogen` and `halogen-*`. The panel serves the files at `/vendor/{id}/`.
     * @param  int  $contract  The version of the theme contract that the stylesheet follows. Write the number itself.
     * @param  string  $directory  Holds `theme.css` and what it loads by paths relative to it. A browser may read all of it.
     */
    public static function make(string $id, int $contract, string $directory): self
    {
        return PackageFiles::isNamespace($id)
            ? new self($id, $contract, $directory)
            : throw new InvalidArgumentException("The ID [{$id}] isn't a theme's: give one in kebab case, such as `soft-theme`, and not `halogen` or `halogen-*`.");
    }

    /** That of a panel that sets none. */
    public function density(Density $density): self
    {
        $this->density = $density;

        return $this;
    }

    /** The panel's own replace them. */
    public function colors(Colors $colors): self
    {
        $this->colors = $colors;

        return $this;
    }
}
