<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Campus;

use Halogen\Action\ExportAction;
use Halogen\Eloquent\Columns;
use Halogen\Export\Csv;
use Halogen\Export\Exporter;
use Halogen\Export\Xlsx;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Table\Lens;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\InvitePage;
use Illuminate\Database\Eloquent\Builder;

final class CampusCourses extends CourseResource
{
    public function slug(): string
    {
        return 'courses';
    }

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::view(), SubNavigationPage::edit(), SubNavigationPage::resource(CampusLessons::class), SubNavigationPage::page(InvitePage::class), SubNavigationPage::page(CoverPage::class)];
    }

    public function relationManagers(): array
    {
        return [];
    }

    public function table(Columns $course): Table
    {
        return parent::table($course)->toolbarActions([ExportAction::make()]);
    }

    public function headerWidgets(): array
    {
        return [LessonFigures::make()->eager()];
    }

    public function export(Columns $course): Exporter
    {
        return Exporter::make()->formats(new Csv, new Xlsx);
    }

    public function lenses(Columns $course): array
    {
        return [
            Lens::make('open-courses')
                ->table(fn (): Table => Table::make([TextColumn::make($course->title), TextColumn::make($course->stage)])->toolbarActions([ExportAction::make(), CloseCourses::class]))
                ->queryUsing(fn (Builder $query) => $query->where('stage', 'open')),
        ];
    }
}
