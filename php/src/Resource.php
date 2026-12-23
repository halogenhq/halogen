<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Support\Name;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Builder;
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

    /** The resource's place in the panel's URLs. */
    public function slug(): string
    {
        return $this->name()->slug();
    }

    public function modelLabel(): string
    {
        return $this->name()->modelLabel();
    }

    public function pluralModelLabel(): string
    {
        return $this->name()->pluralModelLabel();
    }

    public function navigationLabel(): string
    {
        return $this->name()->navigationLabel();
    }

    /**
     * The column that a record goes by, in its page's title and in the toast of its save.
     *
     * @param  Columns<TModel>  $columns
     * @return Column<TModel, mixed>|null
     */
    public function recordTitle(Columns $columns): ?Column
    {
        return null;
    }

    /**
     * The records that the user reaches. The list, each page of a record and each write start from it.
     *
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public function query(Builder $query): Builder
    {
        return $query;
    }

    /**
     * Changes the values that the edit page's form starts with.
     *
     * @param  TModel  $record
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    public function mutateBeforeFill(Model $record, array $attributes): array
    {
        return $attributes;
    }

    /**
     * Changes the validated values before they fill a new record.
     *
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    public function mutateBeforeCreate(array $attributes): array
    {
        return $attributes;
    }

    /**
     * Changes the validated values before they fill the record.
     *
     * @param  TModel  $record
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    public function mutateBeforeSave(Model $record, array $attributes): array
    {
        return $attributes;
    }

    /**
     * Each hook runs in the write's transaction, which an exception rolls back.
     *
     * @param  TModel  $record
     */
    public function beforeCreate(Model $record): void {}

    /** @param TModel $record */
    public function afterCreate(Model $record): void {}

    /** @param TModel $record The record with its changes, which it hasn't saved yet. */
    public function beforeSave(Model $record): void {}

    /** @param TModel $record */
    public function afterSave(Model $record): void {}

    /** @param TModel $record */
    public function beforeDelete(Model $record): void {}

    /** @param TModel $record */
    public function afterDelete(Model $record): void {}

    /** @return class-string<TModel> */
    final public function model(): string
    {
        return $this->model;
    }

    /**
     * What `query()` leaves the user, for a query of your own.
     *
     * @return Builder<TModel>
     */
    final public function scopedQuery(): Builder
    {
        /** @var TModel $model */
        $model = new $this->model;
        /** @var Builder<TModel> $query */
        $query = $this->query($model->newQuery());

        return Eloquent\Conditions::grouped($query);
    }

    final public function resolveForm(): Form
    {
        return $this->form(new Columns($this->model));
    }

    final public function resolveTable(): Table
    {
        return $this->table(new Columns($this->model));
    }

    /** @return Column<TModel, mixed>|null */
    final public function resolveRecordTitle(): ?Column
    {
        return $this->recordTitle(new Columns($this->model));
    }

    private function name(): Name
    {
        return new Name(class_basename($this->model));
    }
}
