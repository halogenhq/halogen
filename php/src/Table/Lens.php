<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\I18n\Words;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/**
 * Another list of a resource's records, at `{resource}/lenses/{name}`, with a table and a query of its own. The records'
 * pages and policy stay the resource's.
 */
final class Lens
{
    public private(set) Icon|CustomIcon|null $icon = null;

    /** @internal */
    public private(set) ?string $ability = null;

    private ?string $label = null;

    /** @var (Closure(): Table)|null */
    private ?Closure $table = null;

    private ?Closure $query = null;

    private function __construct(public readonly string $name) {}

    /** @param string $name In kebab case, as in `low-stock`, which gives the label. */
    public static function make(string $name): self
    {
        return new self($name);
    }

    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    /**
     * It takes all that the resource's own table does.
     *
     * @param  Closure(): Table  $table
     */
    public function table(Closure $table): self
    {
        $this->table = $table;

        return $this;
    }

    /**
     * Keeps some of the records that the user reaches through the resource. Give the order to the table's `defaultSort()`.
     *
     * @template TModel of Model
     *
     * @param  Closure(Builder<TModel>): mixed  $query
     */
    public function queryUsing(Closure $query): self
    {
        $this->query = $query;

        return $this;
    }

    /**
     * Opens the lens to a user whom the policy's method allows, beside its `viewAny`. It leaves the others' sub-navigation,
     * and its pages refuse them. The records themselves are the policy's and the query's to guard.
     */
    public function visibleFor(string $ability): self
    {
        $this->ability = $ability;

        return $this;
    }

    /** @internal */
    public function shownLabel(): string
    {
        return $this->label ?? Words::text(Str::ucfirst(str_replace('-', ' ', $this->name)));
    }

    /** @internal */
    public function resolveTable(): Table
    {
        return $this->table === null ? Table::make([]) : ($this->table)();
    }

    /**
     * @internal
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public function narrow(Builder $query): Builder
    {
        if ($this->query !== null) {
            ($this->query)($query);
        }

        return $query;
    }
}
