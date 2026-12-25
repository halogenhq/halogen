<?php

declare(strict_types=1);

namespace Halogen\Health;

use Halogen\Action\NoInput;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\HasNavigationBadge;
use Halogen\Page;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;

/**
 * The checks' last results, with the runs before them.
 *
 * @extends Page<NoInput>
 */
final class HealthPage extends Page implements HasNavigationBadge
{
    protected string $data = NoInput::class;

    public function __construct(private readonly Health $plugin) {}

    public function slug(): string
    {
        return 'health';
    }

    public function title(): string
    {
        return __('Health');
    }

    public function ability(): string
    {
        return 'viewHealth';
    }

    public function navigationIcon(): Icon
    {
        return Icon::HeartPulse;
    }

    public function navigationGroup(): ?string
    {
        return $this->plugin->navigationGroup;
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $count = LatestRun::get()->problems()->count();

        return $count === 0 ? null : new NavigationBadge((string) $count, Color::Danger);
    }

    public function form(Columns $columns): Form
    {
        return Form::make([]);
    }

    public function table(): string
    {
        return HealthRuns::class;
    }

    public function headerActions(): array
    {
        return [RunHealthChecks::class];
    }

    public function headerWidgets(): array
    {
        return [HealthChecks::class];
    }
}
