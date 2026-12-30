<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\Form;
use Halogen\Form\FormComponent;
use Halogen\Form\Layout;
use Halogen\Form\Shown;
use Halogen\Form\ShownForm;
use Halogen\Form\TakesLayoutColumns;
use Halogen\Schema\Absent;
use Halogen\Schema\EntryBase;
use Halogen\Schema\Map;
use Halogen\Schema\RepeatableEntry as Schema;
use Halogen\Support\Responsive;
use Halogen\Table\Computed;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/** Repeats entries for each related record, or for each item of a list that a column holds. */
final class RepeatableEntry extends Entry
{
    use TakesLayoutColumns;

    /**
     * @internal
     *
     * @var class-string<Model|Input>|null
     */
    public private(set) ?string $item = null;

    /** @var list<FormComponent> */
    private array $components = [];

    /** @var Map<int>|null */
    private ?Map $grid = null;

    /** @var list<TableColumn> */
    private array $table = [];

    private bool $isContained = true;

    /** @internal */
    public private(set) int $maxItems = 1000;

    /** @param ModelColumn<*, array<mixed>|Collection<array-key, mixed>> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Repeats the related records that the user lists in their own resource.
     *
     * @param  Relation<*>  $relation
     */
    public static function relationship(Relation $relation): self
    {
        return new self($relation);
    }

    /**
     * What each item shows: entries of its own columns, and layouts of them. A list's item is a class that implements
     * `Input`, whose constructor takes the item's values by name.
     *
     * @template TItem of Model|Input
     *
     * @param  class-string<TItem>  $item
     * @param  Closure(Columns<TItem>): list<FormComponent>  $components
     */
    public function schema(string $item, Closure $components): self
    {
        $this->item = $item;
        $this->components = $components(new Columns($item));
        foreach ($this->components as $component) {
            $component->hideWithin(new Shown);
        }
        self::share($this->entries());
        foreach (Form::layoutsOf($this->components) as $layout) {
            $layout->shown->askRecord();
        }

        return $this;
    }

    /** @param int|array<string, int> $columns Lays the items out side by side, as many as fit, or how many by the container's size. */
    public function grid(int|array $columns): self
    {
        $this->grid = is_int($columns) ? Responsive::columns($columns) : Responsive::counts($columns);

        return $this;
    }

    /** @param list<TableColumn> $columns Shows the items as rows. Each column heads one component of the `schema()`, in order. */
    public function table(array $columns): self
    {
        $this->table = $columns;

        return $this;
    }

    /** Leaves out the card around each item. */
    public function withoutContainer(): self
    {
        $this->isContained = false;

        return $this;
    }

    /** A record with more items answers 413. */
    public function maxItemsForProcessing(int $items): self
    {
        $this->maxItems = $items;

        return $this;
    }

    /**
     * @internal
     *
     * @return list<Entry>
     */
    public function entries(): array
    {
        return self::within($this->components);
    }

    public function accepts(): array
    {
        return [ValueKind::Json];
    }

    /** @internal */
    public function problems(): array
    {
        $layouts = array_filter($this->components, fn (FormComponent $component): bool => $component instanceof Layout);
        $entries = $this->entries();

        return [
            ...parent::problems(),
            ...array_keys(array_filter([
                'shows nothing of its items: name their entries with schema().' => $entries === [],
                'has a table() whose columns don\'t match its schema(), one for each component.' => $this->table !== [] && count($this->table) !== count($this->components),
                'loads its items with the record, so they hold no lazy() section.' => array_any($entries, fn (Entry $entry): bool => $entry->shown->lazy !== null),
                'shows an action on an item, and the resource\'s actions run on its records: remove it.' => array_any($entries, fn (Entry $entry): bool => $entry->suffixAction !== null)
                    || array_any($layouts, fn (FormComponent $layout): bool => $layout->actions() !== []),
                'asks visibleWhen() or hiddenWhen() of an item, and only the record of a View page answers them: put the condition around the entry.' => array_any(Form::layoutsOf($this->components), fn (Layout $layout): bool => $layout->shown->asksRecord),
                'shows the columns of its items alone: take the relations and the repeated entries out of its schema().' => array_any($entries, fn (Entry $entry): bool => $entry instanceof self
                    || ! $entry->column instanceof ModelColumn && ! $entry->column instanceof Computed),
            ])),
        ];
    }

    /** @internal */
    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        $of = $form->ofItems();
        $children = $table = [];
        foreach ($this->components as $at => $component) {
            $child = $component->toSchema($of);
            if ($child !== null) {
                $children[] = $child;
                $table[] = isset($this->table[$at]) ? $this->table[$at]->toSchema() : null;
            }
        }

        return new Schema(
            $base,
            $children,
            $this->columns ?? new Map(['default' => 1]),
            contained: $this->isContained ? Absent::Property : false,
            grid: $this->grid ?? Absent::Property,
            table: $this->table === [] ? Absent::Property : array_values(array_filter($table)),
        );
    }
}
