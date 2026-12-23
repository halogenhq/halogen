<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Form\Select;
use Halogen\PanelResources;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Translation\PotentiallyTranslatedString;

/**
 * The records that a relationship field chooses from: those that the user reaches in their own resource.
 *
 * @internal
 */
final readonly class RelatedRecords
{
    public function __construct(private PanelResources $resources, private RecordValues $values) {}

    /** @return Closure(string, mixed, Closure(string): PotentiallyTranslatedString): void */
    public function rule(Select $select, ?Model $record): Closure
    {
        return function (string $attribute, mixed $value, Closure $fail) use ($select, $record): void {
            /** @var Closure(string): PotentiallyTranslatedString $fail */
            $held = $record?->getRawOriginal($select->name());
            // The record keeps one that left the user's reach.
            $isHeld = is_scalar($held) && is_scalar($value) && (string) $held === (string) $value;
            if (! $isHeld && ! (is_int($value) || is_string($value)) || ! $isHeld && ! $this->reaches($select, $value)) {
                $fail('validation.exists')->translate();
            }
        };
    }

    public function title(Select $select, Model $record): ?string
    {
        $related = $record->getAttribute($select->relation());
        $name = $select->column->name();
        $title = $related instanceof Model ? $this->values->attributes($related, [$name])[$name] ?? null : null;

        return is_scalar($title) ? (string) $title : null;
    }

    private function reaches(Select $select, int|string $key): bool
    {
        $relation = $select->belongsTo();
        $related = $relation->getRelated();
        /** @var Builder<Model> $query */
        $query = $this->resources->ofModel($related::class)?->scopedQuery() ?? $related->newQuery();

        return RecordQuery::whereKeyIs($query, $relation->getOwnerKeyName(), $key)->exists();
    }
}
