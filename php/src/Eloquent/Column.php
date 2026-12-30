<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * @template-covariant TModel of Model|Input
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
        /** @internal Whether a search tells its case and its accents apart. */
        public bool $isExact = false,
    ) {}

    /**
     * @internal
     *
     * @return self<TModel, TValue>
     */
    public function exactly(): self
    {
        return new self($this->model, $this->name, $this->isInput, isExact: true);
    }

    /**
     * @internal The column's value in a language, at the JSON path that Laravel's grammars read.
     *
     * @return self<TModel, TValue>
     */
    public function inLocale(string $locale): self
    {
        return new self($this->model, "{$this->name}->{$locale}", $this->isInput, $this->isExact);
    }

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
        return is_a($this->model, Model::class, true) ? new $this->model : throw new LogicException("[{$this->name}] is no column of a model.");
    }

    /** @internal What the model casts the column to, or the type of the action's input would. */
    public function cast(): ?string
    {
        return is_a($this->model, Input::class, true)
            ? InputClass::castOf($this->model, $this->name)
            : ModelCast::of($this->holder(), $this->name);
    }

    /** @internal Whether it is a value of an action's input, which no table holds. */
    public function isOfAction(): bool
    {
        return is_a($this->model, Input::class, true);
    }

    /**
     * A misspelt relation reads as a column, so this keeps the name for the boot check to report. Analysis refuses it.
     *
     * @return RelatedColumn<*, mixed>
     */
    public function __get(string $name): RelatedColumn
    {
        if (! is_a($this->model, Model::class, true)) {
            throw new LogicException("[{$this->name}] is no relation of a model.");
        }

        return new RelatedColumn($this->model, $this->name, null, $name);
    }
}
