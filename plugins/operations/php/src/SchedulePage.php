<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\NoInput;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\HasNavigationBadge;
use Halogen\Page;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;

/**
 * The tasks of the application's schedule, under the plugin's `scheduleMonitor()`.
 *
 * @extends Page<NoInput>
 */
#[Navigation(icon: Icon::CalendarClock, sort: 5)]
#[Slug('schedule')]
final class SchedulePage extends Page implements HasNavigationBadge
{
    use PlacedByPlugin;

    protected string $data = NoInput::class;

    public function title(): string
    {
        return __('Schedule');
    }

    public function ability(): string
    {
        return 'viewOperations';
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $count = app(ScheduledTasks::class)->failing();

        return $count === 0 ? null : new NavigationBadge((string) $count, Color::Danger);
    }

    public function form(Columns $columns): Form
    {
        return Form::make([]);
    }

    public function table(): string
    {
        return ScheduledTasks::class;
    }
}
