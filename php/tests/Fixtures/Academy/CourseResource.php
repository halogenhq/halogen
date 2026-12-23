<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\ForceDeleteBulkAction;
use Halogen\Action\RestoreBulkAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TrashedFilter;

/** @extends \Halogen\Resource<Course> */
class CourseResource extends Resource
{
    protected string $model = Course::class;

    public function tenantOwnershipRelationship(Columns $course): Relation
    {
        return $course->publication;
    }

    public function recordTitle(Columns $course): Column
    {
        return $course->title;
    }

    public function form(Columns $course): Form
    {
        return Form::make([
            TextInput::make($course->title)->required()->maxLength(120),
            TextInput::make($course->stage)->readOnly(),
            FileUpload::make($course->cover)->disk('local')->directory('covers')->image()->maxSize(100),
        ]);
    }

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::view(), SubNavigationPage::edit(), SubNavigationPage::resource(LessonResource::class), SubNavigationPage::page(InvitePage::class), SubNavigationPage::page(OutlinePage::class)];
    }

    public function relationManagers(): array
    {
        return [CourseLessons::class];
    }

    public function table(Columns $course): Table
    {
        return Table::make([TextColumn::make($course->title)->searchable()->sortable(), TextColumn::make($course->stage)])
            ->filters([TrashedFilter::make()])
            ->recordActions([EditAction::make(), Open::class, Close::class, Reopen::class, DeleteAction::make(), ForceDeleteAction::make()])
            ->toolbarActions([OpenSelected::class, DeleteBulkAction::make(), RestoreBulkAction::make(), ForceDeleteBulkAction::make()]);
    }
}
