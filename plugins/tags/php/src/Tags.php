<?php

declare(strict_types=1);

namespace Halogen\Tags;

use Halogen\Eloquent\Column;
use Halogen\Entries\TextEntry;
use Halogen\Form\CustomField;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\Check;
use Halogen\RelatedValues\ImportsValue;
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
use Illuminate\Validation\ValidationException;
use Spatie\Tags\HasTags;
use Spatie\Tags\Tag;

/**
 * The tags of one type that a model carries, for a field, a column, an entry and a filter:
 *
 *     Tags::ofType('topic')->createsTagsFor('create')->input($meetup->input('topics'))
 *
 * @extends RelatedValue<Model, array<array{id?: int, name: string}>>
 *
 * @implements ImportsValue<array<array{id?: int, name: string}>>
 */
final class Tags extends RelatedValue implements ImportsValue, SearchesOptions
{
    private const int MOST_FOUND = 50;

    private ?string $createAbility = null;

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
     * Lets those create a tag by its name whom the ability allows, which the panel asks for the tag's model and lists among
     * its own: `create` is the policy's method. Everyone else chooses among the tags that exist.
     */
    public function createsTagsFor(string $ability): self
    {
        $this->createAbility = $ability;

        return $this;
    }

    /**
     * The field that writes the tags.
     *
     * @param  Column<Model, mixed>  $column  An `input()`, since no column of the record holds them.
     */
    public function input(Column $column): CustomField
    {
        $this->owner = $column->model();

        return CustomField::related($column, $this, TagsPlugin::COMPONENT)->props(['labels' => [
            'remove' => __('Remove :name'),
            'create' => __('Create “:name”'),
            'empty' => __('No tags match.'),
            'placeholder' => __('New tag'),
        ]]);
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
        return SelectFilter::query($name)->multiple()->searchable()->searchResultsUsing($this->search(...))->optionLabelsUsing($this->labels(...));
    }

    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        return $this->carried($records)->map(fn (Collection $tags): array => array_values($tags->map(fn (Tag $tag): array => ['id' => self::keyOf($tag), 'name' => TagNames::of($tag)])->all()));
    }

    public function check(?Model $record, mixed $value, Check $check): void
    {
        $known = $this->known($value);
        $mayCreate = null;
        $refused = [];
        foreach (array_values($value) as $at => $tag) {
            $id = self::idOf($tag);
            $refusal = match (true) {
                $id !== null => $known->has($id) ? null : __('The tag isn\'t one of this field\'s.'),
                self::nameOf($tag) === '' => __('A new tag needs a name.'),
                default => ($mayCreate ??= $this->mayCreate($check)) ? null : __('Choose one of the tags that exist.'),
            };
            if ($refusal !== null) {
                $refused["{$check->field}.{$at}"] = $refusal;
            }
        }
        if ($refused !== []) {
            throw ValidationException::withMessages($refused);
        }
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $held = $this->of($record);
        $known = $this->known($value);
        $tags = [];
        foreach ($value as $tag) {
            $id = self::idOf($tag);
            $tags[] = $id === null ? self::nameOf($tag) : $known->get($id);
        }
        $record->syncTagsWithType(array_filter($tags), TagNames::stored($this->type)); // @phpstan-ignore method.notFound (Of HasTags, which problems() asks for.)
        $record->unsetRelation('tags');
        [$old, $new] = [self::listed($held), self::listed($this->of($record))];

        return $old === $new ? null : new Change($old, $new);
    }

    public function replicate(Model $source, Model $copy, Save $save): void
    {
        self::relation($copy)->syncWithoutDetaching($this->of($source)->modelKeys());
    }

    /** A tag is its ID, whatever its name is meanwhile, and their order is the type's own. */
    public function version(mixed $value): mixed
    {
        return collect($value)->map(fn (mixed $tag): string|int => self::idOf($tag) ?? 'new '.self::nameOf($tag))->sort()->values()->all();
    }

    public function import(string $cell, Check $check): array
    {
        $names = array_values(array_unique(array_filter(array_map(trim(...), explode(',', $cell)), fn (string $name): bool => $name !== '')));
        /** @var Collection<int, Tag> $existing */
        $existing = TagNames::model()::findManyFromString($names, TagNames::stored($this->type));

        return array_map(function (string $name) use ($existing): array {
            $tag = $existing->first(fn (Tag $tag): bool => $tag->matchesString($name));

            return $tag === null ? ['name' => $name] : ['id' => self::keyOf($tag), 'name' => TagNames::of($tag)];
        }, $names);
    }

    /** @return array<string> */
    public function search(string $search): array
    {
        return self::options($this->query()->where(fn (Builder $tags) => TagNames::search($tags, $search))->ordered()->limit(self::MOST_FOUND)->get());
    }

    /** @return array<string> */
    public function labels(array $values): array
    {
        return self::options($this->known(array_map(fn (string $id): array => ['id' => $id], $values)));
    }

    public function schema(JsonSchema $schema): Type
    {
        return $schema->array()->items($schema->object([
            'id' => $schema->integer()->description('A tag that exists.'),
            'name' => $schema->string()->description('Alone, a new tag.')->required(),
        ]));
    }

    public function abilities(): array
    {
        return $this->createAbility === null ? [] : [[$this->createAbility, TagNames::model()]];
    }

    public function problems(): array
    {
        $model = TagNames::model();

        return [
            ...($this->owner === null || in_array(HasTags::class, class_uses_recursive($this->owner), true) ? [] : ["writes the tags of {$this->owner}, which carries none. Add Spatie's HasTags trait to it."]),
            ...((new $model)->getKeyType() === 'int' ? [] : ["needs tags with an integer key, which {$model} hasn't."]),
        ];
    }

    private function mayCreate(Check $check): bool
    {
        return $this->createAbility !== null && $check->allows($this->createAbility, TagNames::model());
    }

    /** @return Builder<Tag> */
    private function query(): Builder
    {
        return TagNames::model()::query()->where('type', TagNames::stored($this->type));
    }

    /**
     * Those that the value names by their IDs, and that are of this type.
     *
     * @param  array<mixed>  $value
     * @return Collection<int, Tag>
     */
    private function known(array $value): Collection
    {
        $ids = array_values(array_filter(array_map(self::idOf(...), $value), is_int(...)));

        return $ids === [] ? new Collection : $this->query()->whereKey($ids)->get()->keyBy(self::keyOf(...));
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
     * @return array<string>
     */
    private static function options(Collection $tags): array
    {
        return $tags->toBase()->mapWithKeys(fn (Tag $tag): array => [self::keyOf($tag) => TagNames::of($tag)])->all();
    }

    /** @return MorphToMany<Tag, Model> */
    private static function relation(Model $record): MorphToMany
    {
        return $record->tags(); // @phpstan-ignore method.notFound (Of HasTags too.)
    }

    private static function keyOf(Tag $tag): int
    {
        $key = $tag->getKey();

        return is_numeric($key) ? (int) $key : 0;
    }

    /** What the item names by an ID, 0 for an ID that no tag has. */
    private static function idOf(mixed $tag): ?int
    {
        $id = is_array($tag) ? $tag['id'] ?? null : null;

        return match (true) {
            $id === null => null,
            is_int($id) => $id,
            is_string($id) && preg_match('/^\d{1,18}$/D', $id) === 1 => (int) $id,
            default => 0,
        };
    }

    private static function nameOf(mixed $tag): string
    {
        $name = is_array($tag) ? $tag['name'] ?? null : null;

        return is_string($name) ? trim($name) : '';
    }
}
