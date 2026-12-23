<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Halogen\Eloquent\Column;
use Illuminate\Database\Eloquent\Model;

/** Copies a record through the resource's create, for the users whom the policy's `view` and `create` allow, and its `replicate` where it has one. */
final class ReplicateAction extends BuiltinAction
{
    /** @var list<string> */
    public private(set) array $excluded = [];

    public private(set) ?Closure $mutate = null;

    /**
     * Leaves values out of the copy, which takes the create form's defaults for them.
     *
     * @param  list<Column<Model, mixed>>  $columns
     */
    public function excludedAttributes(array $columns): self
    {
        $this->excluded = array_map(fn (Column $column): string => $column->name(), $columns);

        return $this;
    }

    /**
     * Changes the values of the create form that the copy starts from, before the create validates them.
     *
     * @template TModel of Model
     *
     * @param  Closure(array<string, mixed>, TModel): array<string, mixed>  $mutate
     */
    public function mutateRecordDataUsing(Closure $mutate): self
    {
        $this->mutate = $mutate;

        return $this;
    }

    public function builtin(): string
    {
        return 'replicate';
    }
}
