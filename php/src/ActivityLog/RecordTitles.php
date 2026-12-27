<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\Eloquent\Conditions;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\FieldAt;
use Halogen\Form\FormTree;
use Halogen\Form\ListField;
use Halogen\Form\OfferedRecords;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Http\RecordValues;
use Halogen\Http\RelatedItems;
use Halogen\Http\RelatedRecords;
use Halogen\Resource;
use Halogen\Support\JsonOrder;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Database\Eloquent\Model;

/**
 * The related records that changes name: which of them the user reaches, and the titles that the user may see.
 *
 * @internal
 *
 * @phpstan-import-type Change from ActivityRecorder
 *
 * @phpstan-type Wanted array{offered: OfferedRecords, type: ?string, keys: array<string, true>}
 * @phpstan-type Beside array{old: array<string, mixed>, new: array<string, mixed>}
 */
final readonly class RecordTitles
{
    public function __construct(private RelatedRecords $related, private RelatedItems $items, private RecordValues $values, private CurrentTenant $tenant) {}

    /**
     * The titles that the log keeps of the records that the changes name, as the writer's form shows them.
     *
     * @param  list<Field>  $fields
     * @param  list<Change>  $changes
     * @param  Model|null  $record  The one that the write left, which holds the type of a polymorphic relation.
     * @return list<Change>
     */
    public function kept(array $fields, array $changes, ?Model $record): array
    {
        $titles = [];
        $held = $record?->getAttributes() ?? [];
        foreach (self::wanted($fields, $changes, beside: ['old' => $held, 'new' => $held]) as $place => $wanted) {
            foreach ($wanted as ['offered' => $offered, 'type' => $type, 'keys' => $keys]) {
                foreach ($this->related->chosen($offered, array_map(strval(...), array_keys($keys))) as $option) {
                    $titles[$place][] = ['value' => $option->value, 'label' => $option->label, ...($type === null ? [] : ['parent' => $type])];
                }
            }
        }

        return array_map(function (array $change) use ($titles): array {
            $labels = array_filter($titles, fn (string $place): bool => self::isUnder($place, $change['field']), ARRAY_FILTER_USE_KEY);

            return $labels === [] ? $change : [...$change, 'labels' => $labels];
        }, $changes);
    }

    /**
     * The record's title, or null for one that the log keeps no value of. What the resource withholds from the program that
     * writes is no secret of the log's.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function of(Resource $resource, Model $record): ?string
    {
        $own = ActivityRecorder::own($resource)->withholding([]);
        $name = $own->resolveRecordTitle()?->name();
        if (! ActivityRecorder::wordsTitles($own) && ($name === null || ActivityRecorder::isSecret($record, $name))) {
            return null;
        }

        return $this->values->title($own, $record);
    }

    /**
     * Looks up what a page of entries names, in one query or two for each field or relation manager that names records.
     *
     * @param  list<Field>  $fields
     * @param  list<list<Change>>  $entries  The changes of each.
     * @param  array<string, \Halogen\Resource<Model>>  $linked  The resources of what relation managers linked, by the prop of each.
     */
    public function named(array $fields, array $entries, array $linked = []): NamedRecords
    {
        $all = $titles = $gone = $reached = $deleted = [];
        foreach ($entries as $changes) {
            foreach (self::wanted($fields, $changes) as $place => $wanted) {
                foreach ($wanted as $type => $of) {
                    $all[$place][$type] = [...$of, 'keys' => ($all[$place][$type]['keys'] ?? []) + $of['keys']];
                }
            }
        }
        foreach ($all as $place => $wanted) {
            foreach ($wanted as ['offered' => $offered, 'type' => $type, 'keys' => $keys]) {
                $keys = array_map(strval(...), array_keys($keys));
                foreach ($this->related->chosen($offered, $keys) as $option) {
                    $titles[$place][(string) $type][$option->value] = $option->label;
                }
                $resource = $this->related->resourceOf($offered);
                if ($resource !== null && $offered->settings->query === null && ! $resource->narrowsQuery()) {
                    $untitled = array_filter($keys, fn (string $key): bool => ! isset($titles[$place][(string) $type][$key]));
                    $gone[$place][(string) $type] = array_fill_keys($this->gone(new ($offered->model), $offered->key, $untitled), true);
                }
            }
        }
        foreach ($linked as $place => $related) {
            $changes = array_filter(array_merge(...$entries), fn (array $change): bool => $change['field'] === $place);
            $keys = array_values(array_unique(array_merge(...array_map(fn (array $change): array => [...RelatedRecords::keys($change['old']) ?? [], ...RelatedRecords::keys($change['new']) ?? []], array_values($changes)))));
            $model = new ($related->model());
            foreach ($related->scopedQuery()->whereKey(array_filter($keys, fn (string $key): bool => Conditions::takesKey($model, $model->getKeyName(), $key)))->get() as $record) {
                $title = $this->of($related, $record);
                $title === null || $titles[$place][''][RelatedItems::text($record->getKey())] = $title;
            }
            if (! $related->narrowsQuery()) {
                $gone[$place][''] = array_fill_keys($this->gone($model, $model->getKeyName(), array_diff($keys, array_map(strval(...), array_keys($titles[$place][''] ?? [])))), true);
            }
        }
        foreach ($this->listed($fields, array_merge(...$entries)) as $place => [$resource, $holder, $keys]) {
            $model = new ($resource->model());
            $keys = array_values(array_filter(array_map(strval(...), array_keys($keys)), fn (string $key): bool => Conditions::takesKey($model, $model->getKeyName(), $key)));
            $found = $keys === [] ? [] : $resource->reachedQuery()->whereKey($keys)->toBase()->pluck($model->getQualifiedKeyName())->map(RelatedItems::text(...))->all();
            $reached[$place] = array_fill_keys($found, true);
            // Nobody can tell any more whether a query that the resource narrows held a record that is gone.
            $deleted[$place] = array_fill_keys($this->gone($model, $model->getKeyName(), array_diff($keys, $found)), ! $resource->narrowsQuery($holder));
        }

        return new NamedRecords($titles, $gone, $reached, $deleted, NamedRecords::keyOf($this->tenant->get()));
    }

    /**
     * @param  array<string>  $keys
     * @return array<string>
     */
    private function gone(Model $model, string $name, array $keys): array
    {
        $keys = array_values(array_filter($keys, fn (string $key): bool => Conditions::takesKey($model, $name, $key)));

        return $keys === [] ? [] : array_diff($keys, $model->newQueryWithoutScopes()->whereIn($name, $keys)->toBase()->pluck($name)->map(RelatedItems::text(...))->all());
    }

    /**
     * The records that the values choose, by the place of the field that chose them and by the type of each.
     *
     * @param  list<Field>  $fields
     * @param  list<Change>  $changes
     * @param  bool  $isWhole  Reads the fields that the user doesn't see too.
     * @param  Beside  $beside  The values beside those of the changes, before and after the write.
     * @param  string  $place  What the fields' places start with.
     * @return array<string, array<string, Wanted>>
     */
    public static function wanted(array $fields, array $changes, bool $isWhole = true, array $beside = ['old' => [], 'new' => []], string $place = ''): array
    {
        $wanted = [];
        foreach (self::values($fields, $changes, $isWhole, $beside, $place) as $at) {
            if (! $at->field instanceof ChoosesRecords) {
                continue;
            }
            $offered = $at->field->relatedRecords();
            $type = $offered === null ? RelatedRecords::type($at->field, $at->values) : null;
            $offered ??= $type === null ? null : $at->field->relatedRecords($type);
            $keys = $offered === null ? [] : RelatedRecords::keys($at->value) ?? [];
            if ($offered === null || $keys === []) {
                continue;
            }
            $wanted[$at->place][(string) $type] ??= ['offered' => $offered, 'type' => $type, 'keys' => []];
            $wanted[$at->place][(string) $type]['keys'] += array_fill_keys($keys, true);
        }

        return $wanted;
    }

    /**
     * The records that the changes hold as items, by the place of their list.
     *
     * @param  list<Field>  $fields
     * @param  list<Change>  $changes
     * @return array<string, array{\Halogen\Resource<Model>, class-string<Model>|null, array<string, true>}>
     */
    private function listed(array $fields, array $changes): array
    {
        $listed = [];
        foreach (self::values($fields, $changes, isWithKept: true) as $at) {
            $list = $at->field;
            // Every row of a join table shows.
            if (! isset(RelatedItems::of([$list])[$list->name()]) || $list instanceof Repeater && $list->isJoinTable) {
                continue;
            }
            assert($list instanceof Repeater || $list instanceof RelatedRecord);
            $key = (string) $list->itemForms()[0]->key;
            $keys = array_filter(array_map(fn (mixed $item): string => RelatedItems::text(is_array($item) ? $item[$key] ?? null : null), $list->itemsIn($at->value)), fn (string $key): bool => $key !== '');
            if ($keys !== []) {
                $listed[$at->place] ??= [$this->items->resourceOf($list), $list->relation?->model(), []];
                $listed[$at->place][2] += array_fill_keys($keys, true);
            }
        }

        return $listed;
    }

    /**
     * Each field with a value of the changes. What stayed as it was needs no name.
     *
     * @param  bool  $isWithKept  Reads the items that the write left as they were too.
     * @param  list<Field>  $fields
     * @param  list<Change>  $changes
     * @param  Beside  $beside
     * @return iterable<FieldAt>
     */
    private static function values(array $fields, array $changes, bool $isWhole = true, array $beside = ['old' => [], 'new' => []], string $place = '', bool $isWithKept = false): iterable
    {
        foreach ($changes as $change) {
            $field = array_find($fields, fn (Field $field): bool => $field->name() === $change['field']);
            if ($field === null || isset($change['label'])) {
                continue;
            }
            [$old, $new] = [$change['old'], $change['new']];
            if ($field instanceof ChoosesRecords) {
                [$from, $to] = [RelatedRecords::keys($old) ?? [], RelatedRecords::keys($new) ?? []];
                [$old, $new] = [array_diff($from, $to), array_diff($to, $from)];
            } elseif (! $isWithKept && $field instanceof ListField && ! $field instanceof RelatedRecord && is_array($old) && is_array($new)) {
                [$old, $new] = [self::without($old, $new), self::without($new, $old)];
            }
            // The type of a polymorphic relation is in a change of its own, or beside the titles where the write kept it.
            $type = array_column($change['labels'][$place.$field->name()] ?? [], 'parent')[0] ?? null;
            $kept = $type === null ? [] : [($field->dependsOn()[0] ?? '') => $type];
            foreach (['old' => $old, 'new' => $new] as $side => $value) {
                yield from FormTree::values([$field], [...$kept, ...$beside[$side], ...array_column($changes, $side, 'field'), $field->name() => $value], $isWhole, place: $place);
            }
        }
    }

    /**
     * The items without those that the others hold, each as often as they hold it.
     *
     * @param  array<array-key, mixed>  $items
     * @param  array<array-key, mixed>  $others
     * @return list<mixed>
     */
    private static function without(array $items, array $others): array
    {
        $textOf = fn (mixed $item): string => json_encode(JsonOrder::sorted($item), JSON_THROW_ON_ERROR);
        $held = array_count_values(array_map($textOf, $others));

        return array_values(array_filter($items, function (mixed $item) use ($textOf, &$held): bool {
            $text = $textOf($item);
            $held[$text] = ($held[$text] ?? 0) - 1;

            return $held[$text] < 0;
        }));
    }

    private static function isUnder(string $place, string $field): bool
    {
        return $place === $field || str_starts_with($place, "{$field}.");
    }
}
