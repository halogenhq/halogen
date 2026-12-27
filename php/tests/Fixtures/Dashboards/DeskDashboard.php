<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Dashboards;

use Halogen\Dashboard;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;

/** @extends Dashboard<SectionFilters> */
final class DeskDashboard extends Dashboard
{
    protected string $filters = SectionFilters::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function hasFiltersInModal(): bool
    {
        return true;
    }

    public function shouldPersistFilters(): bool
    {
        return true;
    }

    public function hasLayouts(): bool
    {
        return false;
    }

    public function filtersForm(Columns $filters): Form
    {
        return Form::make([Select::make($filters->section)->options(['news' => 'News', 'tutorials' => 'Tutorials'])->nullable()])->columns(2);
    }

    public function widgets(): array
    {
        return [PendingComments::class];
    }
}
