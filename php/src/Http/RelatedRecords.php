<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\Dialect;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\OfferedRecords;
use Halogen\Form\SubmittedForm;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\SelectOption;
use Halogen\Table\Filter;
use Halogen\Table\SelectFilter;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Pagination\LengthAwarePaginator;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Translation\PotentiallyTranslatedString;
use SortDirection;

/**
 * The records that a relationship's field or filter chooses from: those that the user lists in their own resource.
 *
 * @internal
 */
#[Scoped]
final readonly class RelatedRecords
{
    public const int LIMIT = 50;

    private const int TREE_LIMIT = 1000;

    public function __construct(private PanelResources $resources, private ResourceAccess $access, private RecordValues $values) {}

    /**
     * Refuses a choice that the record doesn't hold yet and that the user can't make.
     *
     * @return Closure(string, mixed, Closure(string): PotentiallyTranslatedString): void
     */
    public function rule(Field&ChoosesRecords $field, ?Model $record, SubmittedForm $form): Closure
    {
        return function (string $attribute, mixed $value, Closure $fail) use ($field, $record, $form): void {
            /** @var Closure(string): PotentiallyTranslatedString $fail */
            $keys = self::keys($value);
            $type = self::type($field, $form->current());
            $offered = $field->relatedRecords($type);
            // The record keeps one that left the user's reach, and the type and the key of a polymorphic relation make one choice.
            $kept = array_filter($form->kept, fn (array $held): bool => $type === self::type($field, $held));
            $added = array_values(array_diff($keys ?? [], ...array_values(array_map(fn (array $held): array => self::keys($held[$field->name()] ?? null) ?? [], $kept))));
            if ($keys === null || is_array($value) !== ($field->link() !== null) || $added !== [] && ($offered === null || ! $this->takes($offered, $added, $record))) {
                $fail($offered->settings->invalidMessage ?? 'validation.exists')->translate();
            }
        };
    }

    /**
     * @return list<SelectOption>
     *
     * @throws AuthorizationException
     */
    public function options(OfferedRecords $offered, ?string $search, ?string $record = null): array
    {
        $query = $this->sorted($offered, $this->matching($offered, $search, $record));
        if ($offered->parent === null) {
            return $this->read($offered, $query->limit($offered->settings->limit));
        }

        return array_values($query->limit(self::TREE_LIMIT)->get()->map(function (Model $one) use ($offered): SelectOption {
            $option = $this->option($offered, $one);
            $parent = $one->getAttribute((string) $offered->parent);

            return is_scalar($parent) ? new SelectOption($option->label, $option->value, parent: (string) $parent) : $option;
        })->all());
    }

    /**
     * @return LengthAwarePaginator<int, SelectOption>
     *
     * @throws AuthorizationException
     */
    public function page(OfferedRecords $offered, ?string $search, int $page, ?string $record = null): LengthAwarePaginator
    {
        return $this->sorted($offered, $this->matching($offered, $search, $record))->paginate($offered->settings->limit, page: $page)
            ->through(fn (Model $one): SelectOption => $this->option($offered, $one));
    }

    /**
     * The options of the keys that the user may choose, in the keys' order.
     *
     * @param  list<string>  $keys
     * @return list<SelectOption>
     */
    public function chosen(OfferedRecords $offered, array $keys): array
    {
        $keys = array_values(array_filter($keys, fn (string $key): bool => Conditions::takesKey(new ($offered->model), $offered->key, $key)));
        if ($keys === [] || $this->resourceOf($offered) === null) {
            return [];
        }
        $query = $this->matching($offered, null, null);
        $places = array_flip($keys);

        return array_values(collect($this->read($offered, $query->whereIn($query->qualifyColumn($offered->key), $keys)))
            ->sortBy(fn (SelectOption $option): int => $places[$option->value] ?? count($places))->all());
    }

    /**
     * The records that the field offers, for a table that sorts them itself.
     *
     * @return Builder<Model>
     *
     * @throws AuthorizationException
     */
    public function offered(OfferedRecords $offered, ?string $record): Builder
    {
        return $this->matching($offered, null, $record)->reorder();
    }

    /**
     * The filters with the options and the related records that load with the list, or none where the user lists none of them.
     *
     * @param  list<Filter>  $filters
     * @return list<Filter>
     */
    public function loaded(array $filters): array
    {
        return array_map(function (Filter $filter): Filter {
            $offered = $filter instanceof SelectFilter && $filter->loadsOptions() ? $filter->offeredRecords() : null;
            if (! $filter instanceof SelectFilter || $offered === null) {
                return $filter instanceof SelectFilter ? $filter->withOptionsOf(Auth::user()) : $filter;
            }
            $options = $this->resourceOf($offered) === null ? [] : $this->read($offered, $this->sorted($offered, $this->matching($offered, null, null))->limit(self::LIMIT + 1));

            return $filter->withLoaded(array_column(array_slice($options, 0, self::LIMIT), 'label', 'value'), count($options) > self::LIMIT);
        }, $filters);
    }

    /**
     * Null where the panel has no resource of the related model, or shares none of its records with the user.
     *
     * @return \Halogen\Resource<Model>|null
     */
    public function resourceOf(OfferedRecords $offered): ?Resource
    {
        $resource = $this->resources->ofModel($offered->model);

        return $resource !== null && $this->access->shares($resource) ? $resource : null;
    }

    /**
     * @return \Halogen\Resource<Model>
     *
     * @throws AuthorizationException
     */
    public function authorized(OfferedRecords $offered): Resource
    {
        $resource = $this->resources->ofModel($offered->model) ?? throw new AuthorizationException;
        $this->access->authorizeShared($resource);

        return $resource;
    }

    public function option(OfferedRecords $offered, Model $record): SelectOption
    {
        $key = $record->getAttribute($offered->key);
        $value = is_scalar($key) || $key instanceof \Stringable ? (string) $key : '';
        $title = $this->values->attributes($record, [$offered->title])[$offered->title] ?? null;
        $settings = $offered->settings;

        return new SelectOption(
            self::text($settings->label, $record) ?? (is_scalar($title) ? (string) $title : $value),
            $value,
            description: self::text($settings->description, $record) ?? Absent::Property,
            image: self::text($settings->image, $record) ?? Absent::Property,
        );
    }

    /**
     * What a field holds, as text. Null where the browser sent what is no key.
     *
     * @return list<string>|null
     */
    public static function keys(mixed $value): ?array
    {
        $keys = is_array($value) ? array_values($value) : ($value === null ? [] : [$value]);

        $texts = array_map(strval(...), array_filter($keys, fn (mixed $key): bool => is_string($key) || is_int($key)));

        return count($texts) === count($keys) ? array_values(array_unique($texts)) : null;
    }

    /** @param array<string, mixed> $values */
    public static function type(Field $field, array $values): ?string
    {
        $type = $values[$field->dependsOn()[0] ?? ''] ?? null;

        return is_string($type) ? $type : null;
    }

    /** @param non-empty-list<string> $keys Distinct ones. */
    private function takes(OfferedRecords $offered, array $keys, ?Model $record): bool
    {
        $isKey = fn (string $key): bool => Conditions::takesKey(new ($offered->model), $offered->key, $key);
        if ($this->resourceOf($offered) === null || ! array_all($keys, $isKey)) {
            return false;
        }
        $query = $this->matching($offered, null, null)->reorder();
        if ($query->whereIn($query->qualifyColumn($offered->key), $keys)->distinct()->count($query->qualifyColumn($offered->key)) !== count($keys)) {
            return false;
        }
        if ($record === null || ! $offered->settings->ignoresRecord) {
            return true;
        }
        $own = $record->getAttribute($offered->key);
        $own = is_scalar($own) ? (string) $own : '';

        return ! in_array($own, $keys, true) && ($offered->parent === null || ! $this->standsUnder($offered, $keys[0], $own));
    }

    /**
     * Whether the record of the key stands somewhere under the other in the tree. It reads past the user's reach, since a
     * record outside it has its place too, and locks each row, so that two saves at once can't close a loop between them.
     */
    private function standsUnder(OfferedRecords $offered, string $key, string $above): bool
    {
        $seen = [];
        while ($key !== '' && ! isset($seen[$key]) && count($seen) < self::TREE_LIMIT) {
            if ($key === $above) {
                return true;
            }
            $seen[$key] = true;
            $parent = (new ($offered->model))->newQueryWithoutScopes()->where($offered->key, $key)->lockForUpdate()->value((string) $offered->parent);
            $key = is_scalar($parent) ? (string) $parent : '';
        }

        return false;
    }

    /**
     * @return Builder<Model>
     *
     * @throws AuthorizationException
     */
    private function matching(OfferedRecords $offered, ?string $search, ?string $record): Builder
    {
        $resource = $this->authorized($offered);
        $query = $resource->scopedQuery();
        $settings = $offered->settings;
        if ($settings->query !== null) {
            $query = Conditions::narrowed($query, $settings->query);
        }
        $names = array_map(fn ($column): string => $column->name(), $settings->searched) ?: [$offered->title];
        $terms = ListSearch::terms($search ?? '');
        $inTrigrams = $terms === [] ? [] : ListSearch::inTrigrams($resource->ownTable());
        foreach ($terms as $term) {
            $query->where(function (Builder $query) use ($names, $term, $inTrigrams): void {
                foreach ($names as $name) {
                    Dialect::whereContains($query, $name, $term, 'or', byTrigrams: in_array($name, $inTrigrams, true));
                }
            });
        }
        $route = $query->getModel()->getRouteKeyName();
        if ($settings->ignoresRecord && $record !== null && Conditions::takesKey($query->getModel(), $route, $record)) {
            $query->where($query->qualifyColumn($route), '!=', $record);
        }

        return $query;
    }

    /**
     * @param  Builder<Model>  $query
     * @return Builder<Model>
     */
    private function sorted(OfferedRecords $offered, Builder $query): Builder
    {
        Dialect::orderBy($query, $offered->title, SortDirection::Ascending);

        return $query->orderBy($query->getModel()->getQualifiedKeyName());
    }

    /**
     * @param  Builder<Model>  $query
     * @return list<SelectOption>
     */
    private function read(OfferedRecords $offered, Builder $query): array
    {
        return array_values($query->get()->map(fn (Model $record): SelectOption => $this->option($offered, $record))->all());
    }

    private static function text(?Closure $of, Model $record): ?string
    {
        $text = $of === null ? null : $of($record);

        return is_string($text) && $text !== '' ? $text : null;
    }
}
