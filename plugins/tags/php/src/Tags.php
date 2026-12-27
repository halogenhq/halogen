<?php

declare(strict_types=1);

namespace Halogen\Tags;

use Halogen\Eloquent\Column;
use Halogen\Entries\TextEntry;
use Halogen\Form\TagsInput;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\Check;
use Halogen\RelatedValues\ImportsValue;
use Halogen\RelatedValues\Option;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Halogen\RelatedValues\SearchesOptions;
use Halogen\Table\SelectFilter;
use Halogen\Table\TextColumn;
use Illuminate\Contracts\JsonSchema\JsonSchema;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphToMany;
use Illuminate\JsonSchema\Types\Type;
use Spatie\Tags\HasTags;
use Spatie\Tags\Tag;

/**
 * The tags of one type that a model carries, for a field, a column, an entry and a filter:
 *
 *     Tags::ofType('topic')->input($meetup->input('topics'))->newTagsFor('create', Tag::class)
 *
 * @extends RelatedValue<Model, list<string>>
 *
 * @implements ImportsValue<list<string>>
 */
final class Tags extends RelatedValue implements ImportsValue, SearchesOptions
{
    private const int MOST_FOUND = 50;

    /** @var class-string|null The model of the field's record. */
    private ?string $owner = null;

    private function __construct(private readonly ?string $type) {}

    public static function ofType(string $type): self
    {
        return new self($type);
    }

    public static function untyped(): self
    {
        return new self(null);
    }

    /**
     * The field that writes the tags, whose value is their names. It takes only the tags that exist, unless its
     * `newTagsFor()` lets the user create others.
     *
     * @param  Column<Model, mixed>  $column  An `input()`, since no column of the record holds them.
     */
    public function input(Column $column): TagsInput
    {
        $this->owner = $column->model();

        return TagsInput::related($column, $this)->withoutNewTags();
    }

    /** The tags' names, as badges. */
    public function column(string $name): TextColumn
    {
        return TextColumn::loaded($name, $this->names(...))->badge();
    }

    /** The tags' names, as badges. */
    public function entry(string $name): TextEntry
    {
        return TextEntry::loaded($name, $this->names(...))->badge();
    }

    /** Keeps the records with any of the chosen tags. */
    public function filter(string $name): SelectFilter
    {
        return $this->filtering($name)->queryUsing(fn (Builder $records, array $tags): Builder => $records->whereHas('tags', fn (Builder $of): Builder => $of->whereKey($tags)));
    }

    /** Keeps the records with every chosen tag. */
    public function filterMatchingAll(string $name): SelectFilter
    {
        return $this->filtering($name)->queryUsing(function (Builder $records, array $tags): void {
            foreach ($tags as $tag) {
                $records->whereHas('tags', fn (Builder $of): Builder => $of->whereKey($tag));
            }
        });
    }

    private function filtering(string $name): SelectFilter
    {
        return SelectFilter::query($name)->multiple()->searchable()
            ->searchResultsUsing(fn (string $search): array => self::options($this->found($search)))
            ->optionLabelsUsing(fn (array $ids): array => self::options($this->query()->whereKey($ids)->get()));
    }

    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        return $this->names($records);
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $held = $this->of($record);
        $names = array_filter(array_map(trim(...), $value), fn (string $name): bool => $name !== '');
        // A name that the record holds stays its own tag, even one that has no name in the user's language.
        $tags = array_map(fn (string $name): Tag|string => $held->first(fn (Tag $tag): bool => TagNames::of($tag) === $name) ?? $name, array_values($names));
        $record->syncTagsWithType($tags, TagNames::stored($this->type)); // @phpstan-ignore method.notFound (Of HasTags, which problems() asks for.)
        $record->unsetRelation('tags');
        [$old, $new] = [self::listed($held), self::listed($this->of($record))];

        return $old === $new ? null : new Change($old, $new);
    }

    /** Their order is the type's own, which the Tags page changes. */
    public function version(mixed $value): mixed
    {
        sort($value);

        return $value;
    }

    public function replicate(Model $source, Model $copy, Save $save): void
    {
        self::relation($copy)->syncWithoutDetaching($this->of($source)->modelKeys());
    }

    public function import(string $cell, Check $check): array
    {
        $names = array_values(array_unique(array_filter(array_map(trim(...), explode(',', $cell)), fn (string $name): bool => $name !== '')));
        $existing = $this->matching($names);

        return array_map(function (string $name) use ($existing): string {
            $tag = $existing->first(fn (Tag $tag): bool => $tag->matchesString($name));

            return $tag === null ? $name : TagNames::of($tag);
        }, $names);
    }

    /** @return list<Option> */
    public function search(string $search): array
    {
        return self::suggested($this->found($search));
    }

    /** @return list<Option> */
    public function labels(array $values): array
    {
        return self::suggested($this->matching($values));
    }

    public function schema(JsonSchema $schema): Type
    {
        return $schema->array()->items($schema->string());
    }

    public function problems(): array
    {
        $model = TagNames::model();

        return [
            ...($this->owner === null || in_array(HasTags::class, class_uses_recursive($this->owner), true) ? [] : ["writes the tags of {$this->owner}, which carries none. Add Spatie's HasTags trait to it."]),
            ...((new $model)->getKeyType() === 'int' ? [] : ["needs tags with an integer key, which {$model} hasn't."]),
        ];
    }

    /** @return Builder<Tag> */
    private function query(): Builder
    {
        return TagNames::model()::query()->where('type', TagNames::stored($this->type));
    }

    /** @return Collection<int, Tag> */
    private function found(string $search): Collection
    {
        return $this->query()->where(fn (Builder $tags) => TagNames::search($tags, $search))->ordered()->limit(self::MOST_FOUND)->get();
    }

    /**
     * This type's tags whose name or slug is one of the names.
     *
     * @param  list<string>  $names
     * @return Collection<int, Tag>
     */
    private function matching(array $names): Collection
    {
        /** @var Collection<int, Tag> */
        return $names === [] ? new Collection : TagNames::model()::findManyFromString($names, TagNames::stored($this->type));
    }

    /** @return Collection<int, Tag> */
    private function of(Model $record): Collection
    {
        return $this->carried(new Collection([$record]))->first() ?? new Collection;
    }

    /**
     * The tags of this type that each record carries, by the record's key.
     *
     * @param  Collection<int, covariant Model>  $records
     * @return \Illuminate\Support\Collection<array-key, Collection<int, Tag>>
     */
    private function carried(Collection $records): \Illuminate\Support\Collection
    {
        $type = TagNames::stored($this->type);

        return $records->toBase()->map(fn (Model $record): Model => $record->withoutRelations())
            ->pipe(fn (\Illuminate\Support\Collection $bare): Collection => new Collection($bare->all()))
            ->load(['tags' => fn (mixed $of) => $of->where($of->qualifyColumn('type'), $type)])
            ->toBase()
            ->mapWithKeys(fn (Model $record): array => [$record->getKey() => $record->getRelation('tags')]);
    }

    /**
     * @param  Collection<int, covariant Model>  $records
     * @return iterable<array-key, list<string>>
     */
    private function names(Collection $records): iterable
    {
        return $this->carried($records)->map(self::listed(...));
    }

    /**
     * @param  Collection<int, Tag>  $tags
     * @return list<string>
     */
    private static function listed(Collection $tags): array
    {
        return array_values($tags->map(TagNames::of(...))->all());
    }

    /**
     * @param  Collection<int, Tag>  $tags
     * @return list<Option>
     */
    private static function suggested(Collection $tags): array
    {
        return array_map(fn (string $name): Option => Option::make($name, $name), self::listed($tags));
    }

    /**
     * @param  Collection<int, Tag>  $tags
     * @return array<string>
     */
    private static function options(Collection $tags): array
    {
        return $tags->toBase()->mapWithKeys(fn (Tag $tag): array => [is_scalar($key = $tag->getKey()) ? (string) $key : '' => TagNames::of($tag)])->all();
    }

    /** @return MorphToMany<Tag, Model> */
    private static function relation(Model $record): MorphToMany
    {
        return $record->tags(); // @phpstan-ignore method.notFound (Of HasTags too.)
    }
}
