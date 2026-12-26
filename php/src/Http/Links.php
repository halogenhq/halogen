<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\Link;
use Halogen\RelatedValues\Change;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

/**
 * The rows of a join table that a many-to-many field reads and writes.
 *
 * @internal
 */
final class Links
{
    /**
     * @param  list<Field>  $fields
     * @return array<string, Link> By the field's name.
     */
    public static function of(array $fields): array
    {
        $links = [];
        foreach ($fields as $field) {
            $link = $field instanceof ChoosesRecords ? $field->link() : null;
            if ($link !== null) {
                $links[$field->name()] = $link;
            }
        }

        return $links;
    }

    /**
     * The key of every record that the join table links, one that the user can't list too. A save that sends it back keeps
     * it, and one that leaves it out unlinks it.
     *
     * @return list<string>
     */
    public static function keys(Model $record, Link $link): array
    {
        if (! $record->exists) {
            return [];
        }

        return array_values(self::relation($record, $link)->allRelatedIds()
            ->map(strval(...))
            ->sort(SORT_NATURAL)->all());
    }

    /**
     * How many records a save with these keys unlinks.
     *
     * @param  array<array-key, mixed>  $keys
     * @return array<class-string<Model>, int>
     */
    public static function dropped(Model $record, Link $link, array $keys): array
    {
        $dropped = count(array_diff(self::keys($record, $link), array_map(fn (mixed $key): string => is_scalar($key) ? (string) $key : '', $keys)));

        return $dropped === 0 ? [] : [self::relation($record, $link)->getRelated()::class => $dropped];
    }

    /**
     * Links the record to these keys alone.
     *
     * @param  list<string>  $keys
     * @return Change|null The keys before and after, or null where the links stayed as they were.
     */
    public static function sync(Model $record, Link $link, array $keys): ?Change
    {
        $changes = self::relation($record, $link)->sync($link->pivot === [] ? $keys : array_fill_keys($keys, $link->pivot));
        $record->unsetRelation($link->relation);

        [$attached, $detached] = [collect($changes['attached'])->map(RelatedItems::text(...)), collect($changes['detached'])->map(RelatedItems::text(...))];
        if ($attached->isEmpty() && $detached->isEmpty()) {
            return null;
        }
        $new = collect($keys);

        return new Change($new->diff($attached)->concat($detached)->sort(SORT_NATURAL)->values()->all(), $new->sort(SORT_NATURAL)->values()->all());
    }

    /** @return BelongsToMany<Model, Model> */
    private static function relation(Model $record, Link $link): BelongsToMany
    {
        $relation = $record->{$link->relation}();
        assert($relation instanceof BelongsToMany);

        return $relation;
    }
}
