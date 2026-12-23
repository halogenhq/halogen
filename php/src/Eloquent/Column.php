<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Database\Eloquent\Model;

/**
 * @template-covariant TModel of Model
 * @template-covariant TValue
 */
final readonly class Column
{
    /**
     * @param  class-string<TModel>  $model
     * @param  bool  $isInput  Whether the form takes the value and no record holds it.
     */
    public function __construct(
        private string $model,
        private string $name,
        public bool $isInput = false,
    ) {}

    /** @return class-string<TModel> */
    public function model(): string
    {
        return $this->model;
    }

    public function name(): string
    {
        return $this->name;
    }

    /** @internal The model that has the column. */
    public function holder(): Model
    {
        return new $this->model;
    }

    /**
     * A misspelt relation reads as a column, so this keeps the name for the boot check to report. Analysis refuses it.
     *
     * @return RelatedColumn<*, mixed>
     */
    public function __get(string $name): RelatedColumn
    {
        return new RelatedColumn($this->model, $this->name, null, $name);
    }
}
