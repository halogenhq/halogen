<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Dashboards;

use Halogen\Action\UrlAction;
use Halogen\Dashboard;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateRangePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends Dashboard<ReportFilters> */
final class ReportsDashboard extends Dashboard
{
    protected string $filters = ReportFilters::class;

    public function ability(): string
    {
        return 'viewAny';
    }

    public function abilityModel(): string
    {
        return Post::class;
    }

    public function filtersForm(Columns $filters): Form
    {
        return Form::make([
            DateRangePicker::make($filters->from, $filters->to)->withoutTime(),
            Select::relationship((new Columns(Post::class))->author->name),
            Toggle::make($filters->featured),
            TextInput::make($filters->fee)->visibleFor('feature'),
            TextInput::make($filters->limit)->integer()->maxValue(50)->default(10),
        ]);
    }

    public function widgets(): array
    {
        return [ReportFigures::make()->eager(), PendingComments::make()->visibleFor('feature', Post::class), Uptime::make()->hiddenByDefault()];
    }

    public function headerActions(): array
    {
        return [ClearReports::class, UrlAction::make('Archive')->urlUsing(fn (): string => DeskDashboard::url(['section' => 'news']))];
    }
}
