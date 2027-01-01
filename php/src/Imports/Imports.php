<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\Field;
use Halogen\Http\ResourceAccess;
use Halogen\I18n\Translations;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

/** @internal */
final readonly class Imports
{
    public function __construct(private ResourceAccess $access) {}

    /**
     * The columns that the user may write, in the import's order.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @return list<OfferedColumn>
     */
    public function columns(Resource $resource, Importer $importer): array
    {
        $offered = [];
        foreach ($importer->columns as $column) {
            $field = self::field($resource, $column);
            if ($field !== null && $this->access->shows($resource, $field, null) && $this->access->edits($resource, $field, null)) {
                $translations = Translations::current();
                $offered = [...$offered, ...$field->isTranslatable()
                    ? array_map(fn (string $locale): OfferedColumn => new OfferedColumn($column, $field, $locale, $translations->names[$locale], $locale === $translations->first()), $translations->locales())
                    : [new OfferedColumn($column, $field)]];
            }
        }

        return $offered;
    }

    /**
     * The form's field that writes the column, or null where it has none.
     *
     * @param  \Halogen\Resource<*>  $resource
     */
    public static function field(Resource $resource, ImportColumn $column): ?Field
    {
        $name = self::name($column);

        return array_find($resource->resolveForm()->fields, function (Field $field) use ($name): bool {
            if ($field->name() !== $name) {
                return false;
            }
            $opened = (clone $field)->open();

            return $opened->isWritable();
        });
    }

    /** The form's field that it writes, or null for a relation that its constructor doesn't take. */
    public static function name(ImportColumn $column): ?string
    {
        $source = $column->column;
        if (! $source instanceof RelatedColumn) {
            return $source->name();
        }
        $relation = (new ($source->model()))->{$source->relation()}();

        return match (true) {
            $column->isSeveral => $relation instanceof BelongsToMany ? $source->relation() : null,
            default => $relation instanceof BelongsTo ? $relation->getForeignKeyName() : null,
        };
    }
}
