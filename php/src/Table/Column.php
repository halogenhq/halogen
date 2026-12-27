<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Http\SafeUrl;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\Alignment;
use Halogen\Schema\CardRole;
use Halogen\Schema\CellState;
use Halogen\Schema\Color;
use Halogen\Schema\Column as Schema;
use Halogen\Schema\ColumnBase;
use Halogen\Schema\ColumnLayoutColumn;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Summarizer as SummarizerSchema;
use Halogen\Schema\VerticalAlignment;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Database\Eloquent\Model;

abstract class Column implements Laid
{
    public private(set) ?string $ability = null;

    /** Whether the list's search looks in the column. */
    public protected(set) bool $isSearchable = false;

    /** @internal */
    public protected(set) bool $isSearchedAlone = false;

    /** @internal */
    public protected(set) bool $isInListSearch = true;

    public protected(set) bool $isSortable = false;

    /** @internal */
    public private(set) bool $isHidden = false;

    /** @internal */
    public private(set) bool $isToggledHidden = false;

    /**
     * @internal
     *
     * @var ModelColumn<Model, mixed>|null The column whose value shows under this one's.
     */
    public protected(set) ?ModelColumn $description = null;

    /** @var list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>> */
    protected array $sortedBy = [];

    /** @var list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>> */
    protected array $searchedBy = [];

    /**
     * @internal
     *
     * @var list<Summarizer>
     */
    public protected(set) array $summarizers = [];

    protected bool $isExact = false;

    protected Nulls $nulls = Nulls::Last;

    protected Collation $collation = Collation::CaseInsensitive;

    /** @internal Whether the values load after the rows show. */
    public protected(set) bool $isLazy = false;

    /** @internal What loads the values of a page's records in one call. */
    public protected(set) ?Closure $load = null;

    protected ?Closure $url = null;

    protected ?Closure $cellColor = null;

    protected ?Closure $cellIcon = null;

    protected ?Closure $cellTooltip = null;

    protected ?Closure $cellDescription = null;

    /** @internal */
    public private(set) bool $isToggleable = false;

    private ?string $label = null;

    protected ?Alignment $alignment = null;

    private ?string $width = null;

    private ?ContainerSize $visibleFrom = null;

    private ?string $headerTooltip = null;

    /** @internal */
    public protected(set) ?CardRole $card = null;

    private bool $grows = false;

    private ?VerticalAlignment $verticalAlignment = null;

    private bool $wrapsHeader = false;

    /** @param ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Computed|RelatedTrend $column */
    final protected function __construct(public readonly ModelColumn|RelatedColumn|Aggregate|Computed|RelatedTrend $column) {}

    /** @return list<ValueKind> */
    abstract public function accepts(): array;

    /** @internal */
    abstract public function toSchema(CardRole|Absent $card): Schema;

    /** The column's name on the wire, where `author__name` is the author's name. */
    public function name(): string
    {
        return $this->column instanceof RelatedColumn ? "{$this->column->relation()}__{$this->column->name()}" : $this->column->name();
    }

    /**
     * The columns that a sort by this one orders by, in turn.
     *
     * @internal
     *
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate>
     */
    public function sortColumns(): array
    {
        return ! $this->isSortable || $this->column instanceof RelatedTrend ? [] : ($this->column instanceof Computed ? $this->sortedBy : [$this->column]);
    }

    /**
     * The columns that the list's search looks in for this one.
     *
     * @internal
     *
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>
     */
    public function searchColumns(): array
    {
        $columns = ! $this->isSearchable || $this->column instanceof Aggregate || $this->column instanceof RelatedTrend ? [] : ($this->column instanceof Computed ? $this->searchedBy : [$this->column]);

        return $this->isExact ? array_map(fn (ModelColumn|RelatedColumn $column): ModelColumn|RelatedColumn => $column->exactly(), $columns) : $columns;
    }

    /**
     * The columns whose text a search compares as it is, whatever place names them.
     *
     * @internal
     *
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>
     */
    public function exactColumns(): array
    {
        return ! $this->isExact ? [] : ($this->column instanceof Computed ? $this->searchedBy : array_filter([$this->column], fn ($column): bool => $column instanceof ModelColumn || $column instanceof RelatedColumn));
    }

    /** @internal */
    public function ordering(): Ordering
    {
        return new Ordering($this->nulls, $this->collation);
    }

    /**
     * What the column's setters contradict.
     *
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        return array_keys(array_filter([
            'has a sortableBy() or a searchableBy(), which only a computed column takes.' => ($this->sortedBy !== [] || $this->searchedBy !== []) && ! $this->column instanceof Computed,
            "can't be sortable(), since PHP computes it. Name the columns that order it with sortableBy()." => $this->isSortable && $this->column instanceof Computed && $this->sortColumns() === [],
            "can't be searchable(), since PHP computes it. Name the columns to look in with searchableBy()." => $this->isSearchable && $this->column instanceof Computed && $this->searchColumns() === [],
            'has withoutListSearch(), which leaves it nothing to search with. Call searchableIndividually() too.' => $this->isSearchable && ! $this->isInListSearch && ! $this->isSearchedAlone,
            "can't be searchable(), since the database computes it." => $this->isSearchable && $this->column instanceof Aggregate,
            'has sortNulls() or sortCollation() without a sort: call sortable().' => ! $this->isSortable && ! $this->ordering()->isDefault(),
            'summarizes values that aren\'t of a column of the model\'s own.' => $this->summarizers !== [] && ! $this->column instanceof ModelColumn,
            'has two summaries of one kind or name: keep one.' => count($this->summarizers) !== count(array_unique(array_map(fn (Summarizer $one): string => $one->key(), $this->summarizers))),
            "can't be sortable(), since it only tells whether there are related records. Sort by a count of them." => $this->isSortable && $this->column instanceof Aggregate && $this->column->function === AggregateFunction::Exists,
        ]));
    }

    /** Replaces the label that the column's name gives. */
    public function label(string $label): static
    {
        $this->label = $label;

        return $this;
    }

    /** @internal */
    public function shownLabel(): string
    {
        return $this->label ?? Words::column($this->column instanceof RelatedColumn ? $this->column->relation() : $this->column->name());
    }

    /** The user sorts the list by the column. A related record's needs a relation to one. */
    public function sortable(): static
    {
        $this->isSortable = true;

        return $this;
    }

    /** Where a sort by the column puts the records without a value, which come last in both directions otherwise. */
    public function sortNulls(Nulls $nulls): static
    {
        $this->nulls = $nulls;

        return $this;
    }

    /** The user shows or hides the column. */
    public function toggleable(): static
    {
        $this->isToggleable = true;

        return $this;
    }

    /** Leaves the column out until the user shows it. */
    public function toggleableHiddenByDefault(): static
    {
        $this->isToggleable = $this->isToggledHidden = true;

        return $this;
    }

    public function alignment(Alignment $alignment): static
    {
        $this->alignment = $alignment;

        return $this;
    }

    /** The CSS width, as in `40%` or `12rem`. */
    public function width(string $width): static
    {
        $this->width = $width;

        return $this;
    }

    /** Hides the column while the table is narrower. */
    public function visibleFrom(ContainerSize $size): static
    {
        $this->visibleFrom = $size;

        return $this;
    }

    public function headerTooltip(string $tooltip): static
    {
        $this->headerTooltip = $tooltip;

        return $this;
    }

    /** Wraps the header's label onto more lines. */
    public function wrapHeader(): static
    {
        $this->wrapsHeader = true;

        return $this;
    }

    public function verticalAlignment(VerticalAlignment $alignment): static
    {
        $this->verticalAlignment = $alignment;

        return $this;
    }

    /** Takes the room that the other columns of a `Split` leave. */
    public function grow(): static
    {
        $this->grows = true;

        return $this;
    }

    /** Heads the card that a narrow list shows of each record. Once one column names its place, the others show where they name one. */
    public function cardTitle(): static
    {
        $this->card = CardRole::Title;

        return $this;
    }

    public function cardDescription(): static
    {
        $this->card = CardRole::Description;

        return $this;
    }

    public function cardBadge(): static
    {
        $this->card = CardRole::Badge;

        return $this;
    }

    public function cardMeta(): static
    {
        $this->card = CardRole::Meta;

        return $this;
    }

    /** Leaves the column out for everyone, and out of the list's search, sort and filters. */
    public function hidden(): static
    {
        $this->isHidden = true;

        return $this;
    }

    /** @return list<SummarizerSchema>|Absent */
    protected function summaries(): array|Absent
    {
        return $this->summarizers === [] ? Absent::Property : array_map(fn (Summarizer $one) => $one->toSchema(), $this->summarizers);
    }

    protected function base(CardRole|Absent $card): ColumnBase
    {
        return new ColumnBase(
            $this->shownLabel(),
            $this->name(),
            searchable: $this->isSearchable && $this->isInListSearch,
            sortable: $this->isSortable,
            toggleable: $this->isToggleable,
            alignment: $this->alignment ?? Absent::Property,
            card: $card,
            grow: $this->grows ?: Absent::Property,
            headerTooltip: $this->headerTooltip ?? Absent::Property,
            searchableIndividually: $this->isSearchable && $this->isSearchedAlone ?: Absent::Property,
            toggledHiddenByDefault: $this->isToggledHidden ? true : Absent::Property,
            verticalAlignment: $this->verticalAlignment ?? Absent::Property,
            visibleFrom: $this->visibleFrom ?? Absent::Property,
            width: $this->width ?? Absent::Property,
            wrapHeader: $this->wrapsHeader ?: Absent::Property,
        );
    }

    /**
     * The column for a user who sees it, and from whom a search or a sort would still tell what it withholds.
     *
     * @internal
     */
    public function withoutQuery(): static
    {
        $column = clone $this;
        $column->isSearchable = $column->isSortable = false;
        $column->summarizers = [];

        return $column;
    }

    /** @internal */
    /** @internal */
    public function shownByDefault(): static
    {
        $column = clone $this;
        $column->isToggledHidden = false;

        return $column;
    }

    public function withoutSearch(): static
    {
        $column = clone $this;
        $column->isSearchable = false;

        return $column;
    }

    /** @internal The column on a page that neither sorts nor searches. */
    public function still(): static
    {
        $column = $this->withoutSearch();
        $column->isSortable = $column->isSearchedAlone = false;

        return $column;
    }

    /** @internal What the closures give the record's cell. */
    public function cell(Model $record): ?CellState
    {
        [$color, $icon, $tooltip, $description, $url] = array_map(
            fn (?Closure $of): mixed => $of === null ? null : $of($record),
            [$this->cellColor, $this->cellIcon, $this->cellTooltip, $this->cellDescription, $this->url],
        );
        $cell = new CellState(
            color: $color instanceof Color || $color instanceof CustomColor ? $color : Absent::Property,
            currency: ($this instanceof TextColumn ? $this->currencyOf($record) : null) ?? Absent::Property,
            description: is_string($description) && $description !== '' ? $description : Absent::Property,
            icon: $icon instanceof Icon || $icon instanceof CustomIcon ? $icon : Absent::Property,
            tooltip: is_string($tooltip) && $tooltip !== '' ? $tooltip : Absent::Property,
            url: is_string($url) && $url !== '' && SafeUrl::isSafe($url) ? $url : Absent::Property,
        );

        return $cell == new CellState ? null : $cell;
    }

    /** @internal On a page that asks for no values once it shows. */
    public function withRows(): static
    {
        $column = clone $this;
        $column->isLazy = false;

        return $column;
    }

    /** @internal What the browser gets of a value that `load` or a closure gave. */
    public function present(mixed $value): mixed
    {
        return $value;
    }

    /** @internal */
    public function columns(): array
    {
        return [$this];
    }

    /** @internal */
    public function laid(array $shown): ?ColumnLayoutColumn
    {
        return in_array($this->name(), $shown, true) ? new ColumnLayoutColumn($this->name()) : null;
    }

    /** @internal */
    public function withoutDescription(): static
    {
        $column = clone $this;
        $column->description = null;

        return $column;
    }

    public function visibleFor(string $ability): static
    {
        $this->ability = $ability;

        return $this;
    }
}
