<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;

/**
 * Changes with each file that the panel's pages load.
 *
 * @internal
 */
final readonly class AssetVersion
{
    public function __construct(private PanelDefinition $panel, private Bundle $bundle, private AssetModules $modules, private PanelStylesheets $stylesheets) {}

    public static function of(PanelDefinition $panel): string
    {
        return (new self($panel, new Bundle($panel), new AssetModules($panel), new PanelStylesheets($panel)))->current();
    }

    public function current(): string
    {
        return $this->bundle->version().$this->modules->version().$this->stylesheets->version().$this->panel->look->version();
    }
}
