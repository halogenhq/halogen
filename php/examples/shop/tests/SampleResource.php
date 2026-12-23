<?php

declare(strict_types=1);

namespace Tests;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Model;

/**
 * A resource whose form or table is a sample's.
 *
 * @extends \Halogen\Resource<Model>
 */
final class SampleResource extends Resource
{
    public function __construct(private readonly Form|Table $sample)
    {
        $column = ($sample instanceof Form ? $sample->fields : $sample->columns)[0]->column;
        $this->model = $column->model();
    }

    public function form(Columns $record): Form
    {
        return $this->sample instanceof Form ? $this->sample : Form::make([]);
    }

    public function table(Columns $record): Table
    {
        return $this->sample instanceof Table ? $this->sample : Table::make([]);
    }
}
