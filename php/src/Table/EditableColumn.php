<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Schema\Absent;
use Halogen\Schema\CellState;
use Illuminate\Database\Eloquent\Model;

/**
 * A column whose cells write the record's, through the field of the same column in the resource's form: its rules, its policy
 * and the resource's hooks apply.
 */
abstract class EditableColumn extends Column
{
    private ?Closure $disabled = null;

    private bool $isLocked = false;

    protected bool $isOptimistic = true;

    /**
     * Disables the cell of each record that the closure returns true for, and refuses its write.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): bool  $disabled
     */
    public function disabledUsing(Closure $disabled): static
    {
        $this->disabled = $disabled;

        return $this;
    }

    /** Shows the new value once the server has saved it, rather than at once. */
    public function withoutOptimistic(): static
    {
        $this->isOptimistic = false;

        return $this;
    }

    /** @internal */
    public function isDisabled(Model $record): bool
    {
        return $this->isLocked || $this->disabled !== null && ($this->disabled)($record);
    }

    /** @internal Whether the cell offers the value that a browser sends. The form's rules decide about any that it takes. */
    public function takes(mixed $value): bool
    {
        return true;
    }

    /** @internal For a user whom the form lets change the column of no record. */
    public function locked(): static
    {
        $column = clone $this;
        $column->isLocked = true;

        return $column;
    }

    /** @internal */
    public function cell(Model $record): ?CellState
    {
        $cell = parent::cell($record);

        return $this->isDisabled($record) ? (new CellState(disabled: true))->over($cell) : $cell;
    }

    /** @internal */
    public function problems(): array
    {
        return [...parent::problems(), ...($this->column instanceof ModelColumn ? [] : ["writes a column of the resource's own model."])];
    }

    protected function shownWithoutOptimistic(): true|Absent
    {
        return $this->isOptimistic ? Absent::Property : true;
    }
}
