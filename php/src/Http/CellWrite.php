<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Form\Field;
use Halogen\Schema\Operation;
use Halogen\Table\Board;
use Halogen\Table\Column;
use Halogen\Table\EditableColumn;
use Halogen\Table\Span;
use Halogen\Table\Tree;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Validation\ValidationException;

/**
 * A write of a column from the list: from its cell, from a card of the board, from a move on the calendar or the
 * planner or from a place in the tree.
 *
 * @internal
 */
final readonly class CellWrite
{
    /** @param string|null $row The column of a record's row, which a move on the planner writes beside the start. */
    private function __construct(private string $name, private ?EditableColumn $column, private ?Board $board, private ?Span $span, private ?string $row = null, private bool $isOfTree = false) {}

    /** Null for a column that the user's list doesn't write. */
    public static function of(ListTable $table, string $name): ?self
    {
        $column = array_find($table->columns, fn (Column $column): bool => $column instanceof EditableColumn && $column->name() === $name);
        $spans = array_filter(array_filter([$table->calendar?->span, $table->planner?->span]), fn (Span $span): bool => array_any($span->moved(), fn (ModelColumn $moved): bool => $moved->name() === $name));
        $row = $table->planner?->span->moves && $table->planner->span->start->name() === $name ? $table->planner->row()?->name() : null;
        $board = in_array($table->board?->column->name(), [$name, $row], true) ? $table->board : null;
        // Of two layouts that start at one column, the one with an end says which a move takes along.
        $span = array_find($spans, fn (Span $span): bool => $span->end !== null) ?? array_first($spans);

        return $column === null && $board === null && $span === null ? null : new self($name, $column instanceof EditableColumn ? $column : null, $board, $span, $row);
    }

    /** Of a record's parent. The form's field says which it takes. */
    public static function ofTree(Tree $tree): self
    {
        return new self($tree->parent, null, null, null, isOfTree: true);
    }

    /**
     * The form's values that the request writes. A record that moves on the calendar or the planner takes its end along, and
     * one that moves to another row of the planner the row's key.
     *
     * @param  array<mixed>  $sent
     * @return array<string, mixed>
     */
    public function values(array $sent): array
    {
        $end = $this->span?->start->name() === $this->name && array_key_exists('end', $sent) ? $this->span->end?->name() : null;

        return [
            $this->name => $sent['value'] ?? null,
            ...($end === null ? [] : [$end => $sent['end']]),
            ...($this->row === null || ! array_key_exists('row', $sent) ? [] : [$this->row => $sent['row']]),
        ];
    }

    /**
     * @param  Model  $record  The locked row.
     * @param  list<Field>  $seen  The form's fields that the user sees on it.
     * @param  array<string, mixed>  $values
     */
    public function authorize(Model $record, array $seen, array $values): void
    {
        $writable = array_filter($seen, fn (Field $field): bool => $field->writesOn(Operation::Edit));
        abort_unless(array_all($values, fn (mixed $value, string $name): bool => array_any($writable, fn (Field $field): bool => $field->name() === $name)), 403);
        abort_if($this->column?->isDisabled($record) ?? false, 403);
    }

    /**
     * @param  list<Field>  $seen
     * @param  array<mixed>  $values
     *
     * @throws ValidationException
     */
    public function validate(array $seen, array $values): void
    {
        // A card moves to the columns of the board, whatever the cell of the same column offers.
        if (! ($this->column?->takes($values[$this->name]) ?? false) && ! ($this->board?->takes($values[$this->name]) ?? false) && $this->span === null && ! $this->isOfTree) {
            $field = array_find($seen, fn (Field $field): bool => $field->name() === $this->name);

            throw ValidationException::withMessages([$this->name => __('validation.in', ['attribute' => $field?->attribute() ?? $this->name])]);
        }
    }

    /**
     * Refuses a move that the board does, and a write that the form's conditions leave out.
     *
     * @param  Model  $record  The locked row as it is stored.
     * @param  array<string, mixed>  $values
     * @param  array<string, mixed>  $attributes  What the form took of them.
     */
    public function refuse(Model $record, array $values, array $attributes): void
    {
        abort_unless(array_diff_key($values, $attributes) === [], 403);
        $column = $this->board?->column->name();
        if ($column === null || ! array_key_exists($column, $attributes)) {
            return;
        }
        $to = (clone $record)->forceFill([$column => $attributes[$column]])->getAttribute($column);
        if ($to !== $record->getAttribute($column)) {
            $this->board->answer($record, $to, Auth::user())->authorize();
        }
    }

    /**
     * Refuses a record that ends before it starts, which a move of one end alone may ask for.
     *
     * @param  Model  $record  The row with its new values.
     * @param  list<Field>  $seen
     */
    public function check(Model $record, array $seen): void
    {
        $end = $this->span?->end?->name();
        if ($end !== null && $this->span->isBackwards($record)) {
            $label = fn (string $name): string => array_find($seen, fn (Field $field): bool => $field->name() === $name)?->attribute() ?? $name;

            throw ValidationException::withMessages([$end => __('validation.after_or_equal', ['attribute' => $label($end), 'date' => $label($this->span->start->name())])]);
        }
    }
}
