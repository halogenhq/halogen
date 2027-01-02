<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Schema\Absent;
use Halogen\Schema\Expr;
use Halogen\Schema\Operation;
use Halogen\Schema\Visibility;
use Illuminate\Database\Eloquent\Model;

/**
 * Where a layout shows and whom it lets change its fields, which each of them takes on: a field that its layout hides or
 * disables submits nothing, and no write reads it.
 *
 * @internal
 */
final class Shown
{
    /** @var list<string> */
    public private(set) array $abilities = [];

    /** @var list<string> Those that must all let the user change its fields. */
    public private(set) array $editableAbilities = [];

    /** @var list<Operation> */
    public private(set) array $hiddenOn = [];

    /**
     * What an infolist's entries and layouts ask of the record.
     *
     * @var list<Closure>
     */
    public private(set) array $conditions = [];

    /** The section that loads its entries as it scrolls into view. */
    public private(set) ?string $lazy = null;

    public private(set) ?Expr $visibleWhen = null;

    public private(set) ?Expr $hiddenWhen = null;

    public private(set) ?Expr $disabledWhen = null;

    /** Whether the conditions ask `visibleWhen()` or `hiddenWhen()` of the record. */
    public private(set) bool $asksRecord = false;

    public function for(string $ability): void
    {
        $this->abilities[] = $ability;
    }

    public function editableFor(string $ability): void
    {
        $this->editableAbilities[] = $ability;
    }

    public function if(Closure $condition): void
    {
        $this->conditions[] = $condition;
    }

    public function loadWith(string $section): void
    {
        $this->lazy = $section;
    }

    public function hideOn(Operation ...$operations): void
    {
        $this->hiddenOn = array_values(array_unique([...$this->hiddenOn, ...$operations], SORT_REGULAR));
    }

    public function showWhen(Expr $condition): void
    {
        $this->visibleWhen = $this->visibleWhen?->and($condition) ?? $condition;
    }

    public function hideWhen(Expr $condition): void
    {
        $this->hiddenWhen = $this->hiddenWhen?->or($condition) ?? $condition;
    }

    public function disableWhen(Expr $condition): void
    {
        $this->disabledWhen = $this->disabledWhen?->or($condition) ?? $condition;
    }

    /** An infolist's record stays as it is on the page, so the server answers its expressions. */
    public function askRecord(): void
    {
        [$visible, $hidden] = [$this->visibleWhen, $this->hiddenWhen];
        if ($visible === null && $hidden === null) {
            return;
        }
        $this->visibleWhen = $this->hiddenWhen = null;
        $this->asksRecord = true;
        $this->if(function (Model $record) use ($visible, $hidden): bool {
            $values = new FormValues($record->attributesToArray());

            return ($visible === null || Condition::holds($visible, $values)) && ($hidden === null || ! Condition::holds($hidden, $values));
        });
    }

    /** Shows, and lets its fields change, only where the layout around it does too. */
    public function within(self $outer): void
    {
        array_map($this->for(...), $outer->abilities);
        $this->hideOn(...$outer->hiddenOn);
        array_map($this->if(...), $outer->conditions);
        if ($outer->lazy !== null) {
            $this->lazy = $outer->lazy;
        }
        if ($outer->visibleWhen !== null) {
            $this->showWhen($outer->visibleWhen);
        }
        if ($outer->hiddenWhen !== null) {
            $this->hideWhen($outer->hiddenWhen);
        }
        array_map($this->editableFor(...), $outer->editableAbilities);
        if ($outer->disabledWhen !== null) {
            $this->disableWhen($outer->disabledWhen);
        }
    }

    /** @return list<string> What it asks the policy for. */
    public function allAbilities(): array
    {
        return [...$this->abilities, ...$this->editableAbilities];
    }

    public function locks(): bool
    {
        return $this->editableAbilities !== [] || $this->disabledWhen !== null;
    }

    /** Whether some users or some records don't show it. */
    public function isConditional(): bool
    {
        return $this->abilities !== [] || $this->conditions !== [] || $this->visibleWhen !== null || $this->hiddenWhen !== null;
    }

    public function toSchema(): Visibility
    {
        return new Visibility($this->hiddenOn ?: Absent::Property, $this->hiddenWhen ?? Absent::Property, $this->visibleWhen ?? Absent::Property);
    }
}
