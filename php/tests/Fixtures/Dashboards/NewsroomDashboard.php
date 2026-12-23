<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Dashboards;

use Halogen\Dashboard;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;

/** @extends Dashboard<SectionFilters> */
final class NewsroomDashboard extends Dashboard
{
    protected string $filters = SectionFilters::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function slug(): string
    {
        return '';
    }

    public function title(): string
    {
        return 'Newsroom';
    }

    public function columns(): int
    {
        return 3;
    }

    public function withoutPanelWidgets(): array
    {
        return [Visitors::class];
    }

    public function filtersForm(Columns $filters): Form
    {
        return Form::make([Select::make($filters->section)->options(['news' => 'News', 'tutorials' => 'Tutorials'])->nullable()])->columns(2);
    }

    public function widgets(): array
    {
        return [PostsOverview::class];
    }
}
