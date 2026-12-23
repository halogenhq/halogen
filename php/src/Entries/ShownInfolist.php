<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\Item;
use Halogen\Form\Shown;
use Halogen\Form\ShownForm;
use Halogen\Schema\Absent;
use Halogen\Schema\EntryAction;
use Illuminate\Database\Eloquent\Model;

/**
 * What the user sees of an infolist on a record.
 *
 * @internal
 */
final readonly class ShownInfolist extends ShownForm
{
    /**
     * @param  Model|null  $record  Null shows what a record would decide on.
     * @param  Closure(string): bool  $allows
     * @param  Closure(list<Item|class-string<Action<*, *>>>): list<EntryAction>  $recordActions
     * @param  bool  $leavesOutLazy  Whether the sections that load on their own stay out.
     */
    public function __construct(private ?Model $record, Closure $allows, private Closure $recordActions, private bool $leavesOutLazy = false)
    {
        parent::__construct([], $allows);
    }

    public function shows(Shown $shown): bool
    {
        return ! ($this->leavesOutLazy && $shown->lazy !== null) && parent::shows($shown) && ($this->record === null || array_all($shown->conditions, fn (Closure $condition): bool => $condition($this->record) === true));
    }

    public function headerActions(array $actions): array|Absent
    {
        /** @var list<Item|class-string<Action<*, *>>> $actions The boot check refuses a form's. */
        return $actions === [] ? Absent::Property : ($this->recordActions)($actions);
    }

    public function suffix(Entry $entry): EntryAction|Absent
    {
        return $entry->suffixAction === null ? Absent::Property : ($this->recordActions)([$entry->suffixAction])[0] ?? Absent::Property;
    }
}
