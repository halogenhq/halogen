<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Halogen\Action\FormAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\Input;
use Halogen\Action\Item;
use Halogen\Action\SaveSectionAction;
use Halogen\Action\UrlAction;
use Halogen\DeclarationCheck;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\MisplacedColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Resource;
use Halogen\Table\Computed;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Contracts\Container\BindingResolutionException;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Database\Eloquent\Relations\Relation as EloquentRelation;
use LogicException;
use TypeError;

/**
 * An infolist and its entries.
 *
 * @internal
 */
final readonly class EntryProblems
{
    public function __construct(private DeclarationCheck $check) {}

    /** @param \Halogen\Resource<Model> $resource */
    public function infolist(Resource $resource): void
    {
        $at = $resource::class.'::infolist()';
        try {
            $infolist = $resource->resolveInfolist();
            if ($infolist === null) {
                return;
            }
            $this->check->colors($at, $infolist);
            $this->entries($at, $resource, $infolist);
            foreach ($infolist->entries as $entry) {
                if ($entry->suffixAction !== null) {
                    $this->shownAction("{$at}: the {$entry->name()} entry", $resource, $entry->suffixAction);
                }
            }
            foreach ($infolist->layouts() as $layout) {
                array_map(fn (Item|string $action) => $this->shownAction("{$at}: ".class_basename($layout), $resource, $action), $layout->recordActions());
            }
        } catch (LogicException|TypeError|BindingResolutionException $error) {
            $this->check->problems[] = "{$at}: ".MisplacedColumn::reason($error, $resource);
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Item|class-string<HasDefinition<*, *>>  $action
     */
    private function shownAction(string $at, Resource $resource, Item|string $action): void
    {
        if ($action instanceof SaveSectionAction || is_string($action) && is_a($action, FormAction::class, true)) {
            $this->check->problems[] = "{$at} shows an action that runs on a form. Name one of the record's.";

            return;
        }
        $bound = $this->check->boundActions->placed($resource, $action);
        if ($bound === null) {
            $this->check->problems[] = "{$at} shows ".(is_string($action) ? $action : $action::class).', which runs only where the table\'s recordActions() or viewHeaderActions() place it: add it to one of them.';
        } elseif ($bound->definition instanceof UrlAction) {
            $this->check->actions->action($resource, "{$at}: [{$bound->name}]", $bound, isPlaced: true);
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  bool  $isModal  Whether an action's modal shows it, which reads the record alone.
     */
    public function entries(string $at, Resource $resource, Infolist $infolist, bool $isModal = false): void
    {
        if ($infolist->hasFields()) {
            $this->check->problems[] = "{$at} holds a field, which only a form fills in. Show the value with an entry.";
        }
        foreach ($infolist->layouts() as $layout) {
            $name = class_basename($layout);
            if (count($layout->actions()) !== count($layout->recordActions())) {
                $this->check->problems[] = "{$at}: {$name} has actions that an infolist shows nowhere. A section's headerActions() alone show there.";
            }
            if ($isModal && $layout->recordActions() !== []) {
                $this->check->problems[] = "{$at}: {$name} has actions, and a modal's content shows none.";
            }
            if ($layout->shown->locks()) {
                $this->check->problems[] = "{$at}: {$name} has editableFor() or disabledWhen(), which lock a form's fields, and an infolist has none. Remove them.";
            }
            if ($isModal && $layout->shown->asksRecord) {
                $this->check->problems[] = "{$at}: {$name} has visibleWhen() or hiddenWhen(), which read the record of a View page: show it in the resource's infolist().";
            }
            $this->check->abilities->shownFor("{$at}: {$name}", $resource, $layout->shown->abilities, $isModal);
        }
        $this->check->drawn($at, [...$infolist->entries, ...$infolist->layouts()]);
        $sources = [];
        foreach ($infolist->entries as $entry) {
            $this->entry("{$at}: ".class_basename($entry), $resource, $entry, $isModal);
            $sources[$entry->name()][] = $entry->column;
        }
        foreach ($sources as $name => $columns) {
            if (array_any($columns, fn (mixed $column): bool => $column != $columns[0] || $column instanceof Computed && count($columns) > 1)) {
                $this->check->problems[] = "{$at}: two entries give [{$name}] values of their own. Name one of them otherwise.";
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function entry(string $at, Resource $resource, Entry $entry, bool $isModal): void
    {
        $at .= " [{$entry->name()}]";
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", $entry->problems()));
        $this->check->abilities->shownFor($at, $resource, $entry->shown->abilities, $isModal);
        $source = $entry->column;
        if ($isModal && ($entry->shown->lazy !== null || $entry->suffixAction !== null || $source instanceof Aggregate || $source instanceof RelatedTrend || $source instanceof RelatedColumn || $source instanceof Relation)) {
            $this->check->problems[] = "{$at} shows in a modal, which reads the record's own columns at once: leave out relations, aggregates, actions and lazy() sections.";

            return;
        }
        if (! $source instanceof Computed && $source->model() !== $resource->model()) {
            $this->check->problems[] = "{$at} names a column of {$source->model()}, but the resource's model is {$resource->model()}. Take it from the method's argument.";

            return;
        }
        match (true) {
            $source instanceof Computed => null,
            $source instanceof Aggregate => $this->check->columns->aggregate($at, $entry, $source),
            $source instanceof RelatedTrend => $this->check->columns->trend($at, $source),
            $source instanceof Relation => null,
            $source instanceof ModelColumn => $this->check->columns->column($at, $source->holder(), $source->name(), $entry->accepts()),
            default => ($holder = $this->check->columns->related($at, $source)) === null ? null : $this->check->columns->relatedColumn($at, $holder, $source->name(), $entry->accepts()),
        };
        if ($entry instanceof ProgressEntry && $entry->maximum instanceof ModelColumn) {
            $this->check->columns->maximum("{$at}: max()", $resource->model(), $entry->maximum);
        }
        if ($entry instanceof TextEntry) {
            $this->peek($at, $entry->column, $entry->peeks, $entry->peeked);
        }
        if ($entry instanceof FileEntry && $entry->names !== null) {
            $this->check->columns->column("{$at}: fileNames()", $entry->names->holder(), $entry->names->name(), [ValueKind::Text, ValueKind::Json]);
        }
        if ($entry instanceof RepeatableEntry && $entry->item !== null) {
            $this->itemEntries($at, $entry, $entry->item);
        }
    }

    /** @param list<string> $entries */
    public function peek(string $at, mixed $column, bool $peeks, array $entries): void
    {
        if (! $peeks || ! $column instanceof RelatedColumn || $column->relationType() === null) {
            return;
        }
        $model = $column->holder()::class;
        $resource = $this->check->resourceOf($model);
        $infolist = $resource === null || $resource->parentResource() !== null ? null : $resource->resolveInfolist();
        if ($resource === null || $infolist === null) {
            $this->check->problems[] = "{$at} peeks at a {$model}, and the panel has no resource of it with an infolist, or only one nested under a parent. Give the model's resource an infolist().";

            return;
        }
        foreach ($entries as $name) {
            if (! array_any($infolist->entries, fn (Entry $entry): bool => $entry->name() === $name)) {
                $this->check->problems[] = "{$at} peeks at [{$name}], and ".$resource::class.'::infolist() has no such entry.';
            }
        }
    }

    /** @param class-string<Model|Input> $item */
    private function itemEntries(string $at, RepeatableEntry $entry, string $item): void
    {
        $source = $entry->column;
        $related = $source instanceof Relation ? (new ($source->model()))->{$source->name()}() : null;
        if ($related instanceof MorphTo || $related instanceof EloquentRelation && $related->getRelated()::class !== $item) {
            $this->check->problems[] = "{$at} repeats the records of {$entry->name()}(), and its schema() shows {$item}.";
        } elseif ($related === null && ! is_a($item, Input::class, true)) {
            $this->check->problems[] = "{$at} repeats the items of a list, and its schema() shows {$item}, which isn't an Input.";
        }
        $this->check->drawn($at, $entry->entries());
        foreach ($entry->entries() as $child) {
            $column = $child->column;
            if (! $column instanceof ModelColumn) {
                continue;
            }
            $place = "{$at}: ".class_basename($child)." [{$child->name()}]";
            array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$place} {$problem}", $child->problems()));
            if ($child instanceof ProgressEntry && $child->maximum instanceof ModelColumn && is_a($item, Model::class, true)) {
                $this->check->columns->maximum("{$place}: max()", $item, $child->maximum);
            }
            if ($child instanceof TextEntry && $child->peeks) {
                $this->check->problems[] = "{$place} peeks at a related record, which an item shows none of.";
            }
            if ($column->model() !== $item) {
                $this->check->problems[] = "{$place} names a column of {$column->model()}, and the items are {$item}.";
            } elseif (is_a($item, Model::class, true)) {
                $this->check->columns->column($place, new $item, $column->name(), $child->accepts());
            } else {
                $cast = $column->cast();
                $kind = $cast === null ? null : ValueKind::ofCast($cast);
                if ($kind !== null && ! in_array($kind, $child->accepts(), true)) {
                    $this->check->problems[] = "{$place} takes ".implode(' or ', array_column($child->accepts(), 'value')).", and the item holds {$kind->value}.";
                }
            }
        }
    }
}
