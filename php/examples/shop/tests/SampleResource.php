<?php

declare(strict_types=1);

namespace Tests;

use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Model;

/**
 * A resource whose form, table or infolist is a sample's.
 *
 * @extends \Halogen\Resource<Model>
 */
final class SampleResource extends Resource
{
    public function __construct(private readonly Form|Table|Infolist $sample)
    {
        $first = match (true) {
            $sample instanceof Form => $sample->fields[0],
            $sample instanceof Table => $sample->columns[0],
            default => $sample->entries[0],
        };
        $this->model = $first->column->model();
    }

    public function form(Columns $record): Form
    {
        return $this->sample instanceof Form ? $this->sample : Form::make([]);
    }

    public function table(Columns $record): Table
    {
        return $this->sample instanceof Table ? $this->sample : Table::make([]);
    }

    public function infolist(Columns $record): ?Infolist
    {
        return $this->sample instanceof Infolist ? $this->sample : null;
    }
}
