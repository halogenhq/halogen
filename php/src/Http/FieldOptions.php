<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\Field;
use Halogen\Form\Select;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/**
 * The options of a form's relationship select, as the user types.
 *
 * @internal
 */
final readonly class FieldOptions
{
    public function __construct(private RelatedRecords $related) {}

    /** @param list<Field> $fields */
    public static function select(array $fields, string $name): Select
    {
        $select = array_find($fields, fn (Field $field): bool => $field->name() === $name);
        abort_unless($select instanceof Select, 404);

        return $select;
    }

    public function answer(Request $request, Select $select): JsonResponse
    {
        $search = ListQuery::text($request->query('search'));

        return response()->json($request->query->has('page')
            ? $this->related->page($select->title(), $search, ListQuery::whole($request->query('page')) ?? 1)->withQueryString()
            : $this->related->options($select->title(), $search));
    }
}
