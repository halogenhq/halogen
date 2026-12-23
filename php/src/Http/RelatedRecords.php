<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\Field;
use Halogen\Form\Select;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\SelectOption;
use Halogen\Table\Filter;
use Halogen\Table\SelectFilter;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Pagination\LengthAwarePaginator;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Translation\PotentiallyTranslatedString;
use SortDirection;

/**
 * The records that a relationship's field or filter chooses from: those that the user lists in their own resource.
 *
 * @internal
 */
final readonly class RelatedRecords
{
    public const int LIMIT = 50;

    public function __construct(private PanelResources $resources, private ResourceAccess $access, private RecordValues $values) {}

    /** @return Closure(string, mixed, Closure(string): PotentiallyTranslatedString): void */
    public function rule(Select $select, ?Model $record): Closure
    {
        return function (string $attribute, mixed $value, Closure $fail) use ($select, $record): void {
            /** @var Closure(string): PotentiallyTranslatedString $fail */
            $held = $record?->getRawOriginal($select->name());
            // The record keeps one that left the user's reach.
            $isHeld = is_scalar($held) && is_scalar($value) && (string) $held === (string) $value;
            if (! $isHeld && ! (is_int($value) || is_string($value)) || ! $isHeld && ! $this->reaches($select->title(), $value)) {
                $fail('validation.exists')->translate();
            }
        };
    }

    public function title(Select $select, Model $record): ?string
    {
        $related = $record->getAttribute($select->title()->relation());

        return $related instanceof Model ? $this->label($related, $select->title()) : null;
    }

    /**
     * The titles of the records that a modal starts with, of those that the user may choose.
     *
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return array<string, string>
     */
    public function labels(array $fields, array $values): array
    {
        $labels = [];
        foreach ($fields as $field) {
            $key = $values[$field->name()] ?? null;
            if ($field instanceof Select && is_scalar($key) && $this->resource($field->title()) !== null) {
                $labels[$field->name()] = ($this->chosen($field->title(), [(string) $key])[0] ?? null)?->label;
            }
        }

        return array_filter($labels, is_string(...));
    }

    /**
     * @param  RelatedColumn<*, mixed>  $title
     * @return list<SelectOption>
     *
     * @throws AuthorizationException
     */
    public function options(RelatedColumn $title, ?string $search): array
    {
        return $this->read($title, $this->matching($title, $search)->limit(self::LIMIT));
    }

    /**
     * @param  RelatedColumn<*, mixed>  $title
     * @return LengthAwarePaginator<int, SelectOption>
     *
     * @throws AuthorizationException
     */
    public function page(RelatedColumn $title, ?string $search, int $page): LengthAwarePaginator
    {
        return $this->matching($title, $search)->paginate(self::LIMIT, page: $page)
            ->through(fn (Model $record): SelectOption => $this->option($title, $record));
    }

    /**
     * The options of the keys that the user may choose.
     *
     * @param  RelatedColumn<*, mixed>  $title
     * @param  list<string>  $keys
     * @return list<SelectOption>
     *
     * @throws AuthorizationException
     */
    public function chosen(RelatedColumn $title, array $keys): array
    {
        $relation = $title->belongsTo();
        $keys = array_filter($keys, fn (string $key): bool => Conditions::takesKey($relation->getRelated(), $relation->getOwnerKeyName(), $key));
        $query = $this->matching($title, null);

        return $this->read($title, $query->whereIn($query->qualifyColumn($relation->getOwnerKeyName()), array_slice($keys, 0, self::LIMIT)));
    }

    /**
     * The filters with the related records that load with the list, or none where the user lists none of them.
     *
     * @param  list<Filter>  $filters
     * @return list<Filter>
     */
    public function loaded(array $filters): array
    {
        return array_map(function (Filter $filter): Filter {
            if (! $filter instanceof SelectFilter || ! $filter->loadsOptions() || ! $filter->column instanceof RelatedColumn) {
                return $filter;
            }
            $title = $filter->column;
            $options = $this->resource($title) === null ? [] : $this->read($title, $this->matching($title, null)->limit(self::LIMIT + 1));

            return $filter->withLoaded(array_column(array_slice($options, 0, self::LIMIT), 'label', 'value'), count($options) > self::LIMIT);
        }, $filters);
    }

    /** @param RelatedColumn<*, mixed> $title */
    private function reaches(RelatedColumn $title, int|string $key): bool
    {
        $query = $this->resource($title)?->scopedQuery();

        return $query !== null && RecordQuery::whereKeyIs($query, $title->belongsTo()->getOwnerKeyName(), $key)->exists();
    }

    /**
     * Null where the panel has no resource of the related model, or the user may not list it.
     *
     * @param  RelatedColumn<*, mixed>  $title
     * @return \Halogen\Resource<Model>|null
     */
    private function resource(RelatedColumn $title): ?Resource
    {
        $resource = $this->resources->ofModel($title->belongsTo()->getRelated()::class);

        return $resource !== null && $this->access->allows($resource, 'viewAny') ? $resource : null;
    }

    /**
     * @param  RelatedColumn<*, mixed>  $title
     * @return Builder<Model>
     *
     * @throws AuthorizationException
     */
    private function matching(RelatedColumn $title, ?string $search): Builder
    {
        $query = ($this->resource($title) ?? throw new AuthorizationException)->scopedQuery();
        if ($search !== null) {
            Dialect::whereContains($query, $title->name(), $search);
        }
        Dialect::orderBy($query, $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($title->name())), SortDirection::Ascending);

        return $query->orderBy($query->getModel()->getQualifiedKeyName());
    }

    /**
     * @param  RelatedColumn<*, mixed>  $title
     * @param  Builder<Model>  $query
     * @return list<SelectOption>
     */
    private function read(RelatedColumn $title, Builder $query): array
    {
        return array_values($query->get()->map(fn (Model $record): SelectOption => $this->option($title, $record))->all());
    }

    /** @param RelatedColumn<*, mixed> $title */
    private function option(RelatedColumn $title, Model $record): SelectOption
    {
        $key = $record->getAttribute($title->belongsTo()->getOwnerKeyName());
        $value = is_scalar($key) || $key instanceof \Stringable ? (string) $key : '';

        return new SelectOption($this->label($record, $title) ?? $value, $value);
    }

    /** @param RelatedColumn<*, mixed> $title */
    private function label(Model $record, RelatedColumn $title): ?string
    {
        $label = $this->values->attributes($record, [$title->name()])[$title->name()] ?? null;

        return is_scalar($label) ? (string) $label : null;
    }
}
