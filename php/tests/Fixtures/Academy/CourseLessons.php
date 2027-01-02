<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\Configured;
use Halogen\Action\CreateAction;
use Halogen\Action\DeleteAction;
use Halogen\Action\UrlAction;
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
    /** @var (Closure(Columns<Lesson>): Table)|null */
    public static ?Closure $table = null;

    /** @var (Closure(): list<CreateAction|UrlAction|Configured|class-string<Action<*, *>>>)|null */
    public static ?Closure $headerActions = null;

    public function relationship(Columns $course): Relation
    {
        return $course->lessons;
    }

    public function form(Columns $lesson): Form
    {
        return Form::make([TextInput::make($lesson->title)->required()]);
    }

    public function headerActions(Columns $lesson): ?array
    {
        return self::$headerActions === null ? null : (self::$headerActions)();
    }

    public function table(Columns $lesson): Table
    {
        return self::$table !== null ? (self::$table)($lesson) : Table::make([TextColumn::make($lesson->title)])->recordActions([Finish::class, DeleteAction::make()]);
    }
}
