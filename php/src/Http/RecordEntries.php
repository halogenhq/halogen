<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Action\Item;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\Trash;
use Halogen\Entries\Entry;
use Halogen\Entries\FileEntry;
use Halogen\Entries\IconEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\ProgressEntry;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\ShownInfolist;
use Halogen\Entries\TextEntry;
use Halogen\Files\RecordFiles;
use Halogen\Form\Field;
use Halogen\Form\ShownForm;
use Halogen\Icons\IconDrawings;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\EntryAction;
use Halogen\Schema\EntryStates;
use Halogen\Schema\Icon;
use Halogen\Schema\Infolist as Schema;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\RecordPeek;
use Halogen\Table\Computed;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Database\Eloquent\Relations\Relation as EloquentRelation;

/**
 * What a record's entries show its user. An entry that they don't see leaves its value and its URL out too, and a related
 * record that they don't reach in its own resource gives no value.
 *
 * @internal
 */
final readonly class RecordEntries
{
    public function __construct(
        private ResourceAccess $access,
        private RecordValues $values,
        private RecordFiles $files,
        private PanelResources $resources,
        private ResourceActions $actions,
        private ActionSchema $actionSchema,
        private ActionStates $actionStates,
        private RelatedTrends $trends,
        private RecordPeeks $peeks,
    ) {}

    /** @param \Halogen\Resource<Model> $resource */
    public function infolist(Resource $resource, Infolist $infolist, Model $record): ViewedRecord
    {
        $shown = $this->shown($resource, $infolist, $record);
        $seen = array_filter($infolist->entries, fn (Entry $entry): bool => $entry->isSeen($shown));

        return new ViewedRecord(
            $infolist->toSchema($shown),
            $this->states($resource, $shown, $infolist->entries, $record, Operation::View),
            array_values(array_unique(array_filter(array_map(fn (Entry $entry): ?string => $entry->shown->lazy, $seen)))),
        );
    }

    /**
     * The states with those of the sections that a page loads as they show.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function whole(Resource $resource, Infolist $infolist, Model $record): EntryStates
    {
        $viewed = $this->infolist($resource, $infolist, $record);
        $values = $viewed->states->values->entries;
        foreach ($viewed->lazy as $section) {
            $values = [...$values, ...$this->section($resource, $infolist, $record, $section)->values->entries];
        }

        return new EntryStates($viewed->states->urls, new Map($values));
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function section(Resource $resource, Infolist $infolist, Model $record, string $section): EntryStates
    {
        return $this->states($resource, $this->shown($resource, $infolist, $record), $infolist->entries, $record, Operation::View, $section);
    }

    /**
     * What an action's modal shows of the record.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function content(Resource $resource, Infolist $content, Model $record): EntryStates
    {
        return $this->states($resource, $this->access->infolist($resource, $record, fn (): array => []), $content->entries, $record, Operation::View);
    }

    /**
     * Those among a form's fields.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Entry>  $entries
     */
    public function form(Resource $resource, array $entries, Model $record, Operation $operation): EntryStates
    {
        return $this->states($resource, $this->access->form($resource, [], $record), $entries, $record, $operation);
    }

    /**
     * What the entries read of an object that is no record, such as the data that a page mounts.
     *
     * @param  list<Entry>  $entries
     */
    public function input(ShownForm $shown, array $entries, Input $input, Operation $operation): EntryStates
    {
        $held = InputClass::values($input);

        return $this->read($shown, array_values(array_filter($entries, fn (Entry $entry): bool => $entry->isSeen($shown))), $held, fn (): Input => $input, null, null, operation: $operation);
    }

    /**
     * What a card over another page shows of the record, without its actions.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $chosen  The entries to show, in their order, or none for all outside the sections that load on their own.
     */
    public function peek(Resource $resource, Infolist $infolist, Model $record, array $chosen): RecordPeek
    {
        $shown = $this->shown($resource, $infolist, $record, isPeek: true, leavesOutLazy: $chosen === []);
        if ($chosen === []) {
            $schema = $infolist->toSchema($shown);
            $chosen = array_map(fn (Entry $entry): string => $entry->name(), array_filter($infolist->entries, fn (Entry $entry): bool => $entry->shown->lazy === null));
        } else {
            $entries = array_map(fn (string $name): ?Entry => array_find($infolist->entries, fn (Entry $entry): bool => $entry->name() === $name && $entry->isSeen($shown)), array_unique($chosen));
            $schema = new Schema(columns: new Map(['default' => 1]), components: $shown->draw(array_values(array_filter($entries))));
        }
        $states = $this->states($resource, $shown, $infolist->entries, $record, Operation::View, chosen: array_values($chosen));
        $values = $states->values->entries;
        unset($values['$peeks']);

        return new RecordPeek($schema, new EntryStates($states->urls, new Map($values), $states->iconNodes), IconDrawings::in($schema) ?? Absent::Property);
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function shown(Resource $resource, Infolist $infolist, Model $record, bool $isPeek = false, bool $leavesOutLazy = false): ShownInfolist
    {
        // A closure reads what the infolist shows of other records, whichever of its entries the user sees.
        if (array_any($infolist->entries, fn (Entry $entry): bool => $entry->shown->conditions !== [])) {
            $this->load($record, $infolist->entries);
        }

        return $this->access->infolist($resource, $record, fn (array $items): array => $isPeek ? [] : $this->recordActions($resource, $items, $record), $leavesOutLazy);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Entry>  $entries
     * @param  string|null  $section  The one that loads on its own, or null for what the page opens with.
     * @param  list<string>|null  $chosen  The names of those to read, whichever section holds them.
     */
    private function states(Resource $resource, ShownForm $shown, array $entries, Model $record, Operation $operation, ?string $section = null, ?array $chosen = null): EntryStates
    {
        $seen = array_values(array_filter($entries, fn (Entry $entry): bool => ($chosen === null ? $entry->shown->lazy === $section : in_array($entry->name(), $chosen, true))
            && ! in_array($operation, $entry->shown->hiddenOn, true) && $entry->isSeen($shown)));
        $withheld = $this->load($record, $seen);
        $columns = self::columnsOf($seen, fn (string $name): bool => $this->isWithheld($resource, $shown, $entries, $record, $name));
        $states = $this->read($shown, $seen, $this->values->attributes($record, $columns), fn (): Model => $record, $resource, $record, $withheld, $operation);
        $peeks = array_filter(array_combine(
            array_map(fn (Entry $entry): string => $entry->name(), $seen),
            array_map(fn (Entry $entry): ?string => $entry instanceof TextEntry ? $this->peeks->url($entry, $record) : null, $seen),
        ), is_string(...));

        return $peeks === [] ? $states : new EntryStates($states->urls, new Map([...$states->values->entries, '$peeks' => new Map($peeks)]), $states->iconNodes);
    }

    /**
     * The columns that the entries read, the maximum of a bar among them.
     *
     * @param  list<Entry>  $entries
     * @param  Closure(string): bool  $isWithheld  Whether the user may not see the column that holds a maximum.
     * @return list<string>
     */
    private static function columnsOf(array $entries, Closure $isWithheld): array
    {
        $names = [];
        foreach ($entries as $entry) {
            if ($entry->column instanceof Column) {
                $names[] = $entry->column->name();
            }
            $maximum = $entry instanceof ProgressEntry && $entry->maximum instanceof Column ? $entry->maximum->name() : null;
            if ($maximum !== null && ! $isWithheld($maximum)) {
                $names[] = $maximum;
            }
        }

        return array_values(array_unique($names));
    }

    /**
     * Whether an entry or a field of the column is kept from the user.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Entry>  $entries
     */
    private function isWithheld(Resource $resource, ShownForm $shown, array $entries, Model $record, string $column): bool
    {
        return array_any($entries, fn (Entry $entry): bool => $entry->column instanceof Column && $entry->column->name() === $column && ! $entry->isSeen($shown))
            || array_any($resource->resolveForm()->fields, fn (Field $field): bool => $field->name() === $column && ! $this->access->shows($resource, $field, $record));
    }

    /**
     * @param  list<Entry>  $entries  Those that the user sees.
     * @param  array<string, mixed>  $held  The values of the columns that they name.
     * @param  Closure(): (Model|Input)  $of  What a closure reads.
     * @param  \Halogen\Resource<Model>|null  $resource
     * @param  Model|null  $record  The record whose policy says who gets the URL of a file that isn't public.
     * @param  list<string>  $withheld  The entries whose records the user doesn't reach.
     */
    private function read(ShownForm $shown, array $entries, array $held, Closure $of, ?Resource $resource, ?Model $record, array $withheld = [], ?Operation $operation = null): EntryStates
    {
        $values = $urls = $icons = $drawn = $maximums = $currencies = $given = [];
        $names = array_values(array_map(fn (Entry $entry): string => $entry->name(), array_filter($entries, fn (Entry $entry): bool => $entry instanceof TextEntry && $entry->isTranslatable)));
        [$held, $locales] = $record === null ? [$held, []] : $this->values->translated($record, $names, $held);
        foreach ($entries as $entry) {
            $renderer = $entry->renderer($operation);
            $read = $renderer ?? $entry;
            $source = $read->column;
            $value = match (true) {
                in_array($entry->name(), $withheld, true) => null,
                $read instanceof RepeatableEntry => $this->items($shown, $read, $held, $of, $resource, $record),
                $read instanceof FileEntry => $this->files->files($resource, $record, $read, $held[$source->name()] ?? null, $of()),
                $source instanceof Computed => $this->values->computed(($source->state)($of())),
                $read instanceof ImageEntry => $this->files->images($resource, $record, $read, $held[$source->name()] ?? null),
                $source instanceof Column => $held[$source->name()] ?? null,
                default => ! $source instanceof Relation && ($holder = $of()) instanceof Model ? $this->values->of($holder, $source) : null,
            };
            if ($renderer !== null) {
                $value = $this->files->text($resource, $source instanceof Column ? $record : null, $renderer, $value);
            }
            if ($read instanceof RepeatableEntry && is_array($value)) {
                /** @var list<EntryStates> $value */
                $drawn = array_merge($drawn, ...array_map(fn (EntryStates $item): array => $item->iconNodes instanceof Map ? $item->iconNodes->entries : [], $value));
                $value = array_map(fn (EntryStates $item): EntryStates => new EntryStates($item->urls, $item->values), $value);
            }
            $values[$entry->name()] = $value;
            if (! in_array($entry->name(), $withheld, true)) {
                $given[$entry->name()] = $entry->onRecord($of());
            }
            if ($entry instanceof IconEntry && $entry->namesIcon()) {
                $icons[] = array_map(fn (mixed $name): ?Icon => is_string($name) ? Icon::tryFrom($name) : null, is_array($value) ? $value : [$value]);
            }
            if ($entry instanceof ProgressEntry && ! in_array($entry->name(), $withheld, true)) {
                $maximums[$entry->name()] = $entry->maximumOf($of(), $held);
            }
            if ($entry instanceof TextEntry && ! in_array($entry->name(), $withheld, true)) {
                $currencies[$entry->name()] = $entry->currencyOf($of());
            }
            $url = $entry->url === null ? null : ($entry->url)($of());
            if (is_string($url) && $url !== '' && SafeUrl::isSafe($url)) {
                $urls[$entry->name()] = $url;
            }
        }

        if ($locales !== []) {
            $values['$locales'] = $locales;
        }
        $maximums = array_filter($maximums, fn (int|float|string|null $maximum): bool => $maximum !== null);
        if ($maximums !== []) {
            $values['$maxValues'] = new Map($maximums);
        }
        $currencies = array_filter($currencies, is_string(...));
        if ($currencies !== []) {
            $values['$currencies'] = new Map($currencies);
        }
        $given = array_filter($given);
        if ($given !== []) {
            $values['$entries'] = new Map($given);
        }
        $drawn = [...$drawn, ...IconDrawings::in($icons, array_values($given))->entries ?? []];

        return new EntryStates(new Map($urls), new Map($values), iconNodes: $drawn === [] ? Absent::Property : new Map($drawn));
    }

    /**
     * @param  array<mixed>  $held
     * @param  Closure(): (Model|Input)  $of
     * @param  \Halogen\Resource<Model>|null  $resource
     * @return list<EntryStates>
     */
    private function items(ShownForm $shown, RepeatableEntry $repeated, array $held, Closure $of, ?Resource $resource, ?Model $record): array
    {
        $items = self::itemsOf($repeated, $repeated->column instanceof Relation ? $of() : $held);
        abort_if(count($items) > $repeated->maxItems, 413);

        return array_map(fn (mixed $item): EntryStates => $this->item($shown->ofItems(), $repeated, $item, $resource, $record), $items);
    }

    /**
     * What the entry repeats: the related records, once they are loaded, or the objects of the list that a column holds.
     *
     * @param  Model|Input|array<mixed>  $of  What holds them, or its values.
     * @return list<Model|array<mixed>>
     */
    public static function itemsOf(RepeatableEntry $repeated, Model|Input|array $of): array
    {
        $source = $repeated->column;
        if ($source instanceof Relation) {
            $items = $of instanceof Model ? $of->getRelation($source->name()) : [];

            /** @var list<Model> */
            return $items instanceof Collection ? array_values($items->all()) : array_filter([$items]);
        }
        $list = json_decode((string) json_encode(is_array($of) ? $of[$source->name()] ?? [] : [], JSON_THROW_ON_ERROR), true);

        return is_array($list) ? array_values(array_filter($list, is_array(...))) : [];
    }

    /** @param \Halogen\Resource<Model>|null $resource */
    private function item(ShownForm $shown, RepeatableEntry $repeated, mixed $item, ?Resource $resource, ?Model $record): EntryStates
    {
        $class = (string) $repeated->item;
        /** @var array<string, mixed> $held */
        $held = is_array($item) ? $item : [];
        $of = fn (): Model|Input => match (true) {
            $item instanceof Model => $item,
            default => InputClass::make(is_a($class, Input::class, true) ? $class : throw new \LogicException("[{$repeated->name()}] reads its items as {$class}, which is no Input."), $held),
        };
        $entries = array_values(array_filter(
            $repeated->entries(),
            fn (Entry $entry): bool => $entry->isSeen($shown) && array_all($entry->shown->conditions, fn (Closure $condition): bool => $condition($of()) === true),
        ));
        if ($item instanceof Model) {
            $held = $this->values->attributes($item, self::columnsOf($entries, fn (): bool => false));
        }
        // The maximum of a bar tells what another entry of the item keeps from the user.
        $hidden = array_diff(self::columnsOf($repeated->entries(), fn (): bool => true), self::columnsOf($entries, fn (): bool => true));
        $held = array_diff_key($held, array_flip($hidden));
        // A related record's own policy guards its files where the panel has a resource for it, and its holder's elsewhere.
        $own = $item instanceof Model ? $this->resources->ofModel($item::class) : null;

        return $this->read($shown, $entries, $held, $of, $own ?? $resource, $own === null ? $record : $item);
    }

    /**
     * Reads what the entries show of other records, each relation in one query.
     *
     * @param  list<Entry>  $entries
     * @return list<string> The entries that the user may read no value of.
     */
    private function load(Model $record, array $entries): array
    {
        $limits = $aggregates = $withheld = [];
        foreach ($entries as $entry) {
            $source = $entry->column;
            if ($source instanceof RelatedColumn) {
                $limits[$source->relation()] = PHP_INT_MAX;
            } elseif ($source instanceof Relation && $entry instanceof RepeatableEntry) {
                $limits[$source->name()] = max($limits[$source->name()] ?? 0, $entry->maxItems + 1);
            } elseif ($source instanceof Aggregate) {
                $aggregates[] = $source;
            } elseif ($source instanceof RelatedTrend && ! $this->trends->load($source, [$record])) {
                $withheld[] = $source->name();
            }
        }
        foreach ($limits as $name => $limit) {
            $record->setRelation($name, $this->related($record, $name, $limit));
        }
        if ($aggregates === [] || ! $record->exists) {
            return $withheld;
        }
        $query = $record->newQueryWithoutScopes()->select($record->getQualifiedKeyName())->whereKey($record->getKey());
        foreach ($aggregates as $aggregate) {
            $relation = $record->{$aggregate->relation()}();
            $related = $relation instanceof EloquentRelation ? $this->resources->ofModel($relation->getRelated()::class) : null;
            if ($related !== null && ! $this->access->shares($related)) {
                $withheld[] = $aggregate->name();

                continue;
            }
            $aggregate->select($query, function (Builder $query) use ($related): void {
                if ($related !== null) {
                    self::keepReached($query, $related->scopedQuery());
                }
            });
        }
        $computed = $query->first();
        foreach ($aggregates as $aggregate) {
            $record->setAttribute($aggregate->name(), $computed?->getAttribute($aggregate->name()));
            $record->syncOriginalAttribute($aggregate->name());
        }

        return $withheld;
    }

    /** @return Collection<int, Model>|Model|null */
    private function related(Model $record, string $name, int $limit): Collection|Model|null
    {
        $relation = $record->{$name}();
        assert($relation instanceof EloquentRelation);
        if ($relation instanceof MorphTo) {
            $one = $relation->getResults();
            $resource = $one instanceof Model ? $this->resources->ofModel($one::class) : null;

            return $one instanceof Model && ($resource === null || $this->access->shares($resource) && $resource->scopedQuery()->whereKey($one->getKey())->exists()) ? $one : null;
        }
        $resource = $this->resources->ofModel($relation->getRelated()::class);
        if ($resource !== null) {
            if (! $this->access->shares($resource)) {
                return null;
            }
            // The record names the one that it belongs to in the trash too.
            Trash::withParent($relation);
            self::keepReached($relation->getQuery(), $relation instanceof BelongsTo ? $resource->reachedQuery() : $resource->scopedQuery());
        }
        if ($limit !== PHP_INT_MAX) {
            $relation->getQuery()->limit($limit);
        }
        $results = $relation->getResults();

        /** @var Collection<int, Model>|Model|null */
        return $results instanceof Collection || $results instanceof Model ? $results : null;
    }

    /**
     * @param  Builder<Model>  $query
     * @param  Builder<Model>  $reached  The records of the resource that the user reaches.
     */
    public static function keepReached(Builder $query, Builder $reached): void
    {
        $key = $reached->getModel()->getQualifiedKeyName();
        $query->whereIn($query->getModel()->getQualifiedKeyName(), $reached->select($key)->reorder()->toBase());
    }

    /**
     * Those of the resource's own actions that the record offers its user.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Item|class-string<Action<*, *>>>  $items
     * @return list<EntryAction>
     */
    private function recordActions(Resource $resource, array $items, Model $record): array
    {
        $drawn = [];
        foreach ($items as $item) {
            $action = $this->actions->placed($resource, $item);
            if ($action === null) {
                continue;
            }
            $state = $this->actionStates->of($resource, [$action], $record)->entries[$action->name] ?? null;
            if ($state !== null) {
                $drawn[] = new EntryAction($this->actionSchema->one($resource, $action), $state);
            }
        }

        return $drawn;
    }
}
