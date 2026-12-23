<?php

declare(strict_types=1);

namespace App\Admin\Dashboards;

use App\Admin\Actions\RemoveBouncedReaders;
use App\Admin\Desk;
use App\Admin\Widgets\NewSubscribers;
use App\Admin\Widgets\PendingComments;
use App\Models\Subscriber;
use Halogen\Dashboard;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateRangePicker;
use Halogen\Form\Form;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\Icon;

/**
 * The community team's own, since readers' addresses are private.
 *
 * @extends Dashboard<DashboardFilters>
 */
final class AudienceDashboard extends Dashboard
{
    protected string $filters = DashboardFilters::class;

    public function ability(): string
    {
        return 'viewAny';
    }

    public function abilityModel(): string
    {
        return Subscriber::class;
    }

    public function title(): string
    {
        return __(Desk::Audience->value);
    }

    /** The item leads its desk, whose name it would repeat. */
    public function navigationLabel(): string
    {
        return __('Overview');
    }

    public function navigationGroup(): string
    {
        return Desk::Audience->value;
    }

    public function navigationIcon(): Icon
    {
        return Icon::ChartLine;
    }

    public function navigationSort(): int
    {
        return 0;
    }

    public function hasFiltersInModal(): bool
    {
        return true;
    }

    public function filtersForm(Columns $filters): Form
    {
        return Form::make([DateRangePicker::make($filters->from, $filters->to)->label(__('Days'))->startLabel(__('From'))->endLabel(__('To'))->withoutTime()]);
    }

    public function widgets(): array
    {
        return [
            // On a phone, its thirty days would be too narrow to read.
            NewSubscribers::make()->cache(600, 3600)->visibleFrom(ContainerSize::Lg),
            PendingComments::make()->poll(30)->placeholderHeight(320),
        ];
    }

    public function headerActions(): array
    {
        return [RemoveBouncedReaders::class];
    }
}
