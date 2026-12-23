<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\DeleteAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Course, Lesson> */
final class CourseLessons extends RelationManager
{
    public function relationship(Columns $course): Relation
    {
        return $course->lessons;
    }

    public function form(Columns $lesson): Form
    {
        return Form::make([TextInput::make($lesson->title)->required()]);
    }

    public function table(Columns $lesson): Table
    {
        return Table::make([TextColumn::make($lesson->title)])->recordActions([Finish::class, DeleteAction::make()]);
    }
}
