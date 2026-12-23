<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Schema\Absent;
use Halogen\Schema\Expr;
use Halogen\Schema\Operation;
use Halogen\Schema\Visibility;

/**
 * Where a layout shows, which each field in it takes on: a field that its layout hides submits nothing, and no write
 * reads it.
 *
 * @internal
 */
final class Shown
{
    /** @var list<string> */
    public private(set) array $abilities = [];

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

    public function for(string $ability): void
    {
        $this->abilities[] = $ability;
    }

    public function if(Closure $condition): void
    {
        $this->conditions[] = $condition;
    }

    public function loadWith(string $section): void
    {
        $this->lazy ??= $section;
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

    /** Shows only where the layout around it does too. */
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
    }

    public function toSchema(): Visibility
    {
        return new Visibility($this->hiddenOn ?: Absent::Property, $this->hiddenWhen ?? Absent::Property, $this->visibleWhen ?? Absent::Property);
    }
}
