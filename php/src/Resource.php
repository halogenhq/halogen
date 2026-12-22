<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Model;

/**
 * @template TModel of Model
 */
abstract class Resource
{
    /** @var class-string<TModel> */
    protected string $model;

    /** @param Columns<TModel> $columns */
    abstract public function form(Columns $columns): Form;

    /** @param Columns<TModel> $columns */
    abstract public function table(Columns $columns): Table;

    /** @return class-string<TModel> */
    final public function model(): string
    {
        return $this->model;
    }

    final public function resolveForm(): Form
    {
        return $this->form(new Columns($this->model));
    }

    final public function resolveTable(): Table
    {
        return $this->table(new Columns($this->model));
    }
}
