<?php

declare(strict_types=1);

namespace Docs\Appearance\Environment;

use Halogen\EnvironmentIndicator;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\Color;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/environment
            ->environmentIndicatorUsing(fn (string $environment): ?EnvironmentIndicator => match ($environment) {
                'local' => null,
                'production' => EnvironmentIndicator::make('Live')->color(Color::Danger),
                default => EnvironmentIndicator::of($environment),
            });
        // #endregion panels/branding/environment
    }
}
