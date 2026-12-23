<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Campus;

use Halogen\Action\DeleteAction;
use Halogen\Action\ExportAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Export\Csv;
use Halogen\Export\Exporter;
use Halogen\Export\Xlsx;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Academy\Lesson;

/** @extends \Halogen\Resource<Lesson> */
final class CampusLessons extends Resource
{
    protected string $model = Lesson::class;

    public function slug(): string
    {
        return 'lessons';
    }

    public function parentRelationship(Columns $lesson): Relation
    {
        return $lesson->course;
    }

    public function recordTitle(Columns $lesson): Column
    {
        return $lesson->title;
    }

    public function form(Columns $lesson): Form
    {
        return Form::make([
            TextInput::make($lesson->title)->required()->maxLength(20),
            TextInput::make($lesson->slug)->required()->alphaDash(),
        ]);
    }

    public function table(Columns $lesson): Table
    {
        return Table::make([TextColumn::make($lesson->title)->sortable(), TextColumn::make($lesson->slug)])
            ->recordActions([DeleteAction::make()])
            ->toolbarActions([ExportAction::make(), MarkLessons::class]);
    }

    public function headerWidgets(): array
    {
        return [LessonFigures::make()->eager()];
    }

    public function export(Columns $lesson): Exporter
    {
        return Exporter::make()->formats(new Csv, new Xlsx);
    }

    public function import(Columns $lesson): Importer
    {
        return Importer::make([ImportColumn::make($lesson->title)->requiredMapping(), ImportColumn::make($lesson->slug)->requiredMapping()]);
    }
}
