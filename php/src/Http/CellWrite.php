<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\Field;
use Halogen\Schema\Operation;
use Halogen\Table\Board;
use Halogen\Table\Calendar;
use Halogen\Table\Column;
use Halogen\Table\EditableColumn;
use Halogen\Table\Tree;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Validation\ValidationException;

/**
 * A write of a column from the list: from its cell, from a card of the board, from a day of the calendar or from
 * a place in the tree.
 *
 * @internal
 */
final readonly class CellWrite
{
    private function __construct(private string $name, private ?EditableColumn $column, private ?Board $board, private ?Calendar $calendar, private bool $isOfTree = false) {}

    /** Null for a column that the user's list doesn't write. */
    public static function of(ListTable $table, string $name): ?self
    {
        $column = array_find($table->columns, fn (Column $column): bool => $column instanceof EditableColumn && $column->name() === $name);
        $board = $table->board?->column->name() === $name ? $table->board : null;
        $calendar = array_any($table->calendar?->moved() ?? [], fn ($moved): bool => $moved->name() === $name) ? $table->calendar : null;

        return $column === null && $board === null && $calendar === null ? null : new self($name, $column instanceof EditableColumn ? $column : null, $board, $calendar);
    }

    /** Of a record's parent. The form's field says which it takes. */
    public static function ofTree(Tree $tree): self
    {
        return new self($tree->parent, null, null, null, isOfTree: true);
    }

    /**
     * The form's values that the request writes. A record that moves on the calendar takes its end along.
     *
     * @param  array<mixed>  $sent
     * @return array<string, mixed>
     */
    public function values(array $sent): array
    {
        $end = $this->calendar?->start->name() === $this->name && array_key_exists('end', $sent) ? $this->calendar->follows() : null;

        return [$this->name => $sent['value'] ?? null, ...($end === null ? [] : [$end => $sent['end']])];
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
     * @param  Model  $record  The locked row, which keeps what it holds though the cell offers it no more.
     * @param  list<Field>  $seen
     * @param  array<mixed>  $values
     *
     * @throws ValidationException
     */
    public function validate(Model $record, array $seen, array $values): void
    {
        $value = $values[$this->name];
        $stored = $record->getRawOriginal($this->name);
        if (is_scalar($value) && is_scalar($stored) && (string) $value === (string) $stored) {
            return;
        }
        // A card moves to the columns of the board, whatever the cell of the same column offers.
        if (! ($this->column?->takes($value) ?? false) && ! ($this->board?->takes($value) ?? false) && $this->calendar === null && ! $this->isOfTree) {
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
        if ($this->board === null) {
            return;
        }
        $to = (clone $record)->forceFill([$this->name => $attributes[$this->name]])->getAttribute($this->name);
        if ($to !== $record->getAttribute($this->name)) {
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
        $end = $this->calendar?->follows();
        if ($end !== null && $this->calendar->isBackwards($record)) {
            $label = fn (string $name): string => array_find($seen, fn (Field $field): bool => $field->name() === $name)?->attribute() ?? $name;

            throw ValidationException::withMessages([$end => __('validation.after_or_equal', ['attribute' => $label($end), 'date' => $label($this->calendar->start->name())])]);
        }
    }
}
