<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\IconPicker;
use Halogen\Form\MorphKey;
use Halogen\Form\Select;
use Halogen\Icons\IconDrawings;
use Halogen\RelatedValues\SearchesOptions;
use Halogen\Schema\SelectOption;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/**
 * The options of a field that chooses, as the user types.
 *
 * @internal
 */
final readonly class FieldOptions
{
    public function __construct(private RelatedRecords $related) {}

    /** @throws AuthorizationException Where the user lists none of the related records. */
    public function answer(Request $request, Field $field): JsonResponse
    {
        $parents = self::parents($request);
        $search = ListQuery::text($request->query('search'));
        $offered = $field instanceof ChoosesRecords ? $field->relatedRecords($parents[0] ?? null) : null;
        if ($offered !== null) {
            $record = ListQuery::text($request->query('record'));

            return response()->json($request->query->has('page') && $offered->parent === null
                ? $this->related->page($offered, $search, ListQuery::whole($request->query('page')) ?? 1, $record)->withQueryString()
                : $this->related->options($offered, $search, $record));
        }
        abort_unless(self::offers($field), 404);
        $values = $request->query('values');
        if ($field->related instanceof SearchesOptions) {
            $found = is_array($values) ? $field->related->labels(ListQuery::texts($values)) : $field->related->search($search ?? '');

            return response()->json(array_map(fn (string $label, int|string $value): SelectOption => new SelectOption($label, (string) $value), array_values($found), array_keys($found)));
        }

        return response()->json(match (true) {
            $field instanceof IconPicker => IconDrawings::options($field->offered(), $search ?? '', ListQuery::whole($request->query('page')) ?? 1),
            // Without a type, or for one that the field doesn't offer.
            ! $field instanceof Select => [],
            is_array($values) && $field->searches() => $field->labelled(ListQuery::texts($values)),
            default => $field->find($search ?? '', $parents),
        });
    }

    /** Whether the server has options of the field that are no related records. */
    public static function offers(Field $field): bool
    {
        return $field instanceof IconPicker || $field instanceof MorphKey || $field->related instanceof SearchesOptions || $field instanceof Select && $field->findsOptions();
    }

    /** @return list<string> */
    public static function parents(Request $request): array
    {
        $asked = $request->query('parent');

        return array_values(array_map(fn (mixed $parent): string => ListQuery::text($parent) ?? '', is_array($asked) ? $asked : [$asked]));
    }
}
