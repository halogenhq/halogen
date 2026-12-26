<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Academy\Course;

/** @extends \Halogen\Resource<Course> */
class ShelfResource extends Resource
{
    protected string $model = Course::class;

    public function form(Columns $course): Form
    {
        return Form::make([]);
    }

    public function table(Columns $course): Table
    {
        return Table::make([TextColumn::make($course->title)]);
    }
}
