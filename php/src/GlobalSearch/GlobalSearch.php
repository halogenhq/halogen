<?php

declare(strict_types=1);

namespace Halogen\GlobalSearch;

use Closure;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Widgets\ListUrl;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * What the command palette finds of a resource's records, and how it shows them.
 *
 *     return GlobalSearch::make([$post->title, $post->user->name])
 *         ->detailsUsing(fn (Post $post): array => [__('Author') => $post->user->name])
 *         ->queryUsing(fn (Builder $query): Builder => $query->with('user'));
 */
final class GlobalSearch
{
    public private(set) int $limit = 10;

    public private(set) int $sort = 0;

    public private(set) ?bool $splitsTerms = null;

    public private(set) bool $ranksResults = false;

    /** @var (Closure(Builder<Model>, string): Builder<Model>)|null */
    public private(set) ?Closure $query = null;

    /** @var (Closure(Model): string)|null */
    public private(set) ?Closure $title = null;

    /** @var (Closure(Model): array<string, string>)|null */
    public private(set) ?Closure $details = null;

    /** @var (Closure(Model): (string|ListUrl<*>|null))|null */
    public private(set) ?Closure $url = null;

    /** @var list<UrlAction> */
    public private(set) array $actions = [];

    /** @param list<Column<Model, mixed>|RelatedColumn<*, mixed>> $columns */
    private function __construct(public readonly array $columns) {}

    /**
     * Looks in these columns of the resource's table, or of the records that belong to it.
     *
     * @param  list<Column<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     */
    public static function make(array $columns): self
    {
        return new self($columns !== [] ? $columns : throw new LogicException('GlobalSearch::make() needs a column to look in.'));
    }

    /** The most records that a search shows, those with the highest keys. */
    public function limit(int $records): self
    {
        $this->limit = $records > 0 ? $records : throw new LogicException('limit() needs at least one record.');

        return $this;
    }

    /** Puts the resource's results after those of a lower number. */
    public function sort(int $order): self
    {
        $this->sort = $order;

        return $this;
    }

    /** Finds a record that holds each word, in any column, whatever the panel's default. */
    public function splitTerms(): self
    {
        $this->splitsTerms = true;

        return $this;
    }

    /** Finds a record that holds the whole search in one column. */
    public function withoutSplitTerms(): self
    {
        $this->splitsTerms = false;

        return $this;
    }

    /**
     * Puts a record that has exactly the search in a column first, then one with a column that starts with it. The
     * database reads every match to compare them.
     */
    public function rankResults(): self
    {
        $this->ranksResults = true;

        return $this;
    }

    /**
     * Narrows the records that the user reaches, or loads what the details read.
     *
     * @template TModel of Model
     *
     * @param  Closure(Builder<TModel>, string): Builder<TModel>  $query
     */
    public function queryUsing(Closure $query): self
    {
        /** @var Closure(Builder<Model>, string): Builder<Model> $query */
        $this->query = $query;

        return $this;
    }

    /**
     * Words a result in place of the record's title.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): string  $title
     */
    public function titleUsing(Closure $title): self
    {
        /** @var Closure(Model): string $title */
        $this->title = $title;

        return $this;
    }

    /**
     * The lines under a result's title, by their labels. Whoever finds the record reads them all.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): array<string, string>  $details
     */
    public function detailsUsing(Closure $details): self
    {
        /** @var Closure(Model): array<string, string> $details */
        $this->details = $details;

        return $this;
    }

    /**
     * Leads a result elsewhere than the record's page. Null keeps that page. A record that the user may view is a
     * result by this URL without a page of its own too.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (string|ListUrl<*>|null)  $url
     */
    public function urlUsing(Closure $url): self
    {
        /** @var Closure(Model): (string|ListUrl<*>|null) $url */
        $this->url = $url;

        return $this;
    }

    /** @param list<UrlAction> $actions The links beside a result. */
    public function actions(array $actions): self
    {
        $this->actions = $actions;

        return $this;
    }
}
