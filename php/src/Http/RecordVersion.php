<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\Field;
use Halogen\Resource;
use Halogen\Stores\StoredRecord;
use Halogen\Stores\VersionsRecords;
use Halogen\Support\RecordKey;
use Illuminate\Database\Eloquent\Model;
use Symfony\Component\HttpKernel\Exception\PreconditionRequiredHttpException;

/**
 * What an edit page carries to tell whether another save changed the record since: the count of its saves, where the
 * resource names a column of it, or else a keyed hash of the columns and the links that the form writes and of
 * `updated_at`, which alone can't tell two saves in one second apart as Laravel stores it.
 *
 * @internal
 */
final class RecordVersion
{
    /**
     * None for a resource whose last save wins.
     *
     * @param  Resource<*>  $resource
     */
    public static function of(Resource $resource, Model $record): int|string|null
    {
        return $resource->hasVersionCheck() ? self::current($resource, $record) : null;
    }

    /**
     * As the browser gets it, or none for a resource whose last save wins.
     *
     * @param  Resource<*>  $resource
     */
    public static function shown(Resource $resource, Model $record): ?string
    {
        return $resource->hasVersionCheck() ? self::tag($resource, $record) : null;
    }

    /** @param Resource<*> $resource */
    public static function tag(Resource $resource, Model $record): string
    {
        return EntityTag::of(self::key($record), self::current($resource, $record));
    }

    /**
     * The version that a write goes over, as its request names it. Null for any, and for a resource whose last save wins.
     *
     * @param  Resource<*>  $resource
     */
    public static function seen(Resource $resource, Model $record, mixed $sent): ?string
    {
        return $resource->hasVersionCheck() ? self::named($sent, self::key($record)) : null;
    }

    /** @throws PreconditionRequiredHttpException Where the request names none. */
    public static function named(mixed $sent, string $key): ?string
    {
        return $sent === null || $sent === '' ? throw self::missing() : EntityTag::version(is_string($sent) ? $sent : '', $key);
    }

    public static function missing(): PreconditionRequiredHttpException
    {
        return new PreconditionRequiredHttpException(Catalog::current()->message('errors.version_missing'));
    }

    public static function key(Model $record): string
    {
        return (string) RecordKey::of($record->getRouteKey());
    }

    /**
     * @param  string|null  $seen  The one that the write goes over, or null for any.
     * @param  Resource<*>  $resource
     */
    public static function isStale(Resource $resource, Model $record, ?string $seen): bool
    {
        return $seen !== null && $resource->hasVersionCheck() && ! hash_equals((string) self::current($resource, $record), $seen);
    }

    /** @param Resource<*> $resource */
    public static function current(Resource $resource, Model $record): int|string
    {
        $store = $resource->recordStore();
        if ($store instanceof VersionsRecords) {
            return StoredRecord::version($store, $record);
        }
        $count = $resource->resolveVersion()?->name();
        if ($count !== null) {
            return self::count($record, $count);
        }

        return substr(hash_hmac('sha256', serialize(self::stored($record, $resource->resolveForm()->fields)), config()->string('app.key')), 0, 16);
    }

    /**
     * @param  list<Field>  $fields
     * @return array<string, mixed>
     */
    private static function stored(Model $record, array $fields): array
    {
        $names = array_map(fn (Field $field): string => $field->name(), $fields);
        $names[] = (string) $record->getUpdatedAtColumn();
        $names[] = $record->getKeyName();
        $stored = array_intersect_key($record->getRawOriginal(), array_flip($names));
        // The rows of a join table and the related records change without the record.
        foreach (Links::of($fields) as $name => $link) {
            $stored[$name] = implode(',', Links::keys($record, $link));
        }
        foreach (RelatedItems::of($fields) as $name => $list) {
            $stored[$name] = array_map(
                fn (Model $row): array => self::stored($row, $list->itemForms()[0]->form->fields),
                app(RelatedItems::class)->rows($record, $list),
            );
        }
        $stored = [...$stored, ...app(RelatedFields::class)->versions($record, $fields)];
        ksort($stored);

        // As text, since an engine reads a number of its own table as one and the form's as the other.
        return array_map(fn (mixed $value): mixed => is_scalar($value) ? (string) $value : $value, $stored);
    }

    /** A record that was just made has no count until it is read. */
    public static function count(Model $record, string $column): int
    {
        $count = $record->getAttribute($column);

        return is_numeric($count) ? (int) $count : 0;
    }
}
