<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Diary;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Workshop\Repair;

/** @extends \Halogen\Resource<Repair> */
class CountedResource extends Resource
{
    protected string $model = Repair::class;

    public function version(Columns $repair): Column
    {
        return $repair->position;
    }

    public function form(Columns $repair): Form
    {
        return Form::make([TextInput::make($repair->input('version'))]);
    }

    public function table(Columns $repair): Table
    {
        return Table::make([]);
    }
}
