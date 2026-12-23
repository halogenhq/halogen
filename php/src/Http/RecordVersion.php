<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\Field;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;

/**
 * What an edit page carries to tell whether another save changed the record since. It is a keyed hash of the columns and
 * the links that the form writes and of `updated_at`, which alone can't tell two saves in one second apart as Laravel stores it.
 *
 * @internal
 */
final class RecordVersion
{
    /** @param Resource<*> $resource */
    public static function of(Resource $resource, Model $record): string
    {
        $fields = $resource->resolveForm()->fields;
        $names = array_map(fn (Field $field): string => $field->name(), $fields);
        $names[] = (string) $record->getUpdatedAtColumn();
        $stored = array_intersect_key($record->getRawOriginal(), array_flip($names));
        // The rows of a join table change without the record.
        foreach (Links::of($fields) as $name => $link) {
            $stored[$name] = implode(',', Links::keys($record, $link));
        }
        ksort($stored);

        // As text, since an engine reads a number of its own table as one and the form's as the other.
        return substr(hash_hmac('sha256', serialize(array_map(
            fn (mixed $value): mixed => is_scalar($value) ? (string) $value : $value,
            $stored,
        )), config()->string('app.key')), 0, 16);
    }
}
