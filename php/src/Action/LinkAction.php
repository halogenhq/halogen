<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Conditions;
use Halogen\Form\OptionSettings;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** Picks related records in a modal of a relation manager, of those that the user lists and the owner doesn't have yet. */
abstract class LinkAction extends BuiltinAction
{
    /** @internal */
    public private(set) bool $isPreloaded = false;

    /** @internal */
    public private(set) bool $opensTable = false;

    /** @var list<Column<Model, mixed>> */
    private array $searched = [];

    private ?Closure $narrow = null;

    /** @internal */
    public function kind(): ActionKind
    {
        return ActionKind::Resource;
    }

    /** Loads the first records as the modal opens, rather than once the user types. */
    public function preload(): static
    {
        $this->isPreloaded = true;

        return $this;
    }

    /** Lets the user pick from the related resource's table too, in a modal over this one. */
    public function pickFromTable(): static
    {
        $this->opensTable = true;

        return $this;
    }

    /**
     * Where the search looks, in place of the record's title.
     *
     * @param  Column<Model, mixed>  $column
     * @param  Column<Model, mixed>  ...$others
     */
    public function searchColumns(Column $column, Column ...$others): static
    {
        $this->searched = array_values([$column, ...$others]);

        return $this;
    }

    /**
     * Narrows the records to pick, and that a link may choose.
     *
     * @template TModel of Model
     *
     * @param  Closure(Builder<TModel>): Builder<TModel>  $narrow
     */
    public function queryUsing(Closure $narrow): static
    {
        $this->narrow = $narrow;

        return $this;
    }

    /**
     * @internal
     *
     * @return list<Column<Model, mixed>>
     */
    public function searched(): array
    {
        return $this->searched;
    }

    /**
     * @internal
     *
     * @param  Closure(Builder<Model>): Builder<Model>  $unlinked  Leaves out what the owner has.
     */
    public function settings(Closure $unlinked): OptionSettings
    {
        $settings = new OptionSettings;
        $settings->searched = $this->searched;
        $settings->opensTable = $this->opensTable;
        $settings->invalidMessage = 'validation.record';
        $narrow = $this->narrow;
        // The host's closure may end in an `orWhere()`.
        $settings->query = $narrow === null ? $unlinked : fn (Builder $query): Builder => $unlinked(Conditions::narrowed($query, $narrow));

        return $settings;
    }
}
