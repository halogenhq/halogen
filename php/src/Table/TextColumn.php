<?php

declare(strict_types=1);

namespace Halogen\Table;

use BackedEnum;
use Closure;
use DateTimeInterface;
use Halogen\Action\Action;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\Markdown;
use Halogen\RichContent\ContentHtml;
use Halogen\RichContent\RichContentRenderer;
use Halogen\Schema\Absent;
use Halogen\Schema\Alignment;
use Halogen\Schema\CardRole;
use Halogen\Schema\TextColumn as Schema;
use Halogen\Support\FormatsText;
use Halogen\Support\PeeksAtRelated;
use Halogen\Support\ShowsEnum;
use Halogen\Support\WithoutIcons;
use Illuminate\Database\Eloquent\Collection as EloquentCollection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasOne;
use Illuminate\Support\Collection;

use function Illuminate\Support\enum_value;

final class TextColumn extends Column
{
    use DescribesCells, FormatsText, NamesColumns, PeeksAtRelated, ShowsEnum, StatesCells, WithoutIcons;

    private bool $wraps = false;

    /** @internal */
    public private(set) bool $isTranslatable = false;

    private ?string $placeholder = null;

    private mixed $default = null;

    /** @internal */
    public private(set) bool $linksToRelated = false;

    private bool $isHtml = false;

    private bool $isMarkdown = false;

    /** @var class-string<Action<*, *>>|null */
    private ?string $action = null;

    private ?string $actionName = null;

    private bool $isWithoutClick = false;

    /**
     * Shows a boolean as Yes or No. Call `list()` or `bulleted()` on a column of a list.
     *
     * @param  ModelColumn<Model, string|int|float|bool|BackedEnum|DateTimeInterface|array<mixed>|Collection<array-key, mixed>>  $column
     */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows the label, the color and the icon of the case that the column holds, of the enum that the model casts it to.
     *
     * @param  ModelColumn<Model, BackedEnum|array<array-key, BackedEnum>|Collection<covariant array-key, covariant BackedEnum>>  $column
     */
    public static function enum(ModelColumn $column): self
    {
        return (new self($column))->ofEnum($column->cast());
    }

    /** @param RelatedColumn<*, string|int|float|bool|BackedEnum|DateTimeInterface> $column */
    public static function relationship(RelatedColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows what the closure returns for a record, under a name of its own.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): mixed  $state
     */
    public static function computed(string $name, Closure $state): self
    {
        return new self(new Computed($name, $state));
    }

    /**
     * Shows what one call loads for all the records of a page, by their keys, as from another service. It loads after the
     * page, as `lazy()` has it.
     *
     * @template TModel of Model
     *
     * @param  Closure(EloquentCollection<int, TModel>): iterable<array-key, mixed>  $load
     */
    public static function loaded(string $name, Closure $load): self
    {
        $column = self::computed($name, fn (): null => null)->lazy();
        $column->load = $load;

        return $column;
    }

    /** Loads the values after the page shows, where the closure of a computed column is slow. */
    public function lazy(): self
    {
        $this->isLazy = true;

        return $this;
    }

    /**
     * How many records the relation relates.
     *
     * @param  Relation<*>  $relation
     */
    public static function count(Relation $relation): self
    {
        return new self(new Aggregate(AggregateFunction::Count, $relation));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column */
    public static function sum(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Sum, $column));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column */
    public static function avg(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Avg, $column));
    }

    /** @param RelatedColumn<*, mixed> $column */
    public static function max(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Max, $column));
    }

    /** @param RelatedColumn<*, mixed> $column */
    public static function min(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Min, $column));
    }

    public function wrap(): self
    {
        $this->wraps = true;

        return $this;
    }

    /** Links each cell to the page of its related record that the row of that record's own list opens for the user, if any. */
    public function urlToRelated(): self
    {
        $this->linksToRelated = true;

        return $this;
    }

    /** Shows what a rich editor wrote, once the server has sanitized it. It leaves out the images that the editor attached. */
    public function html(): self
    {
        $this->isHtml = true;

        return $this;
    }

    /** Shows Markdown as HTML, once the server has sanitized it. */
    public function markdown(): self
    {
        $this->isMarkdown = true;

        return $this;
    }

    /**
     * Runs one of the list's `recordActions()` on a click on the cell, where the record offers it.
     *
     * @param  class-string<Action<*, *>>  $action
     */
    public function action(string $action): self
    {
        $this->action = $action;

        return $this;
    }

    /** Leaves a click on the cell without what a click on its row does. */
    public function withoutClick(): self
    {
        $this->isWithoutClick = true;

        return $this;
    }

    /** @internal */
    public function rendersHtml(): bool
    {
        return $this->isHtml || $this->isMarkdown;
    }

    /** @internal The value as sanitized HTML, or null for a blank one. */
    public function render(mixed $value): ?string
    {
        $html = match (true) {
            $this->isMarkdown => is_string($value) ? Markdown::make($value)->toHtml() : '',
            is_string($value), is_array($value) => RichContentRenderer::make()->render($value, fn (): null => null),
            default => '',
        };

        return ContentHtml::isBlank($html) ? null : $html;
    }

    /**
     * @internal
     *
     * @return class-string<Action<*, *>>|null
     */
    public function clickAction(): ?string
    {
        return $this->action;
    }

    /** @internal */
    public function present(mixed $value): mixed
    {
        return $this->rendersHtml() ? $this->render($value) : $value;
    }

    /** @internal With the name that the list's row actions give the action, or null where none of them is it. */
    public function running(?string $name): self
    {
        $column = clone $this;
        $column->actionName = $name;

        return $column;
    }

    /** Foots the column with what its values come to, over the page, over every record that the list keeps and over each group. */
    public function summarize(Summarizer ...$summarizers): self
    {
        array_push($this->summarizers, ...array_values($summarizers));

        return $this;
    }

    /** How a sort by the column compares its text, as `Collation::Binary` for codes. */
    public function sortCollation(Collation $collation): self
    {
        $this->collation = $collation;

        return $this;
    }

    /** What an empty value shows. */
    public function placeholder(string $placeholder): self
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    /** The value that an empty one shows as. */
    public function default(mixed $value): self
    {
        $this->default = enum_value($value);

        return $this;
    }

    /** Shows, sorts and searches a translated column in the language that the list's switcher picks. */
    public function translatable(): self
    {
        $this->isTranslatable = true;

        return $this;
    }

    public function accepts(): array
    {
        if ($this->isTranslatable) {
            return [ValueKind::Json];
        }
        if ($this->column instanceof Aggregate && $this->column->picked() === null) {
            return [ValueKind::Number];
        }
        if ($this->rendersHtml()) {
            return $this->isMarkdown ? [ValueKind::Text] : [ValueKind::Text, ValueKind::Json];
        }

        return ($this->isList || $this->isBulleted || $this->listLimit !== null) && $this->column instanceof ModelColumn ? [ValueKind::Json]
            : ($this->showsMoment() ? [ValueKind::Date] : [ValueKind::Text, ValueKind::Number, ValueKind::Boolean, ValueKind::Date]);
    }

    /** @internal */
    public function problems(): array
    {
        return [
            ...parent::problems(),
            ...$this->formatProblems(),
            ...$this->peekProblems(),
            ...$this->enumProblems(),
            ...array_keys(array_filter([
                'is translatable(), which only a column of the record itself is.' => $this->isTranslatable && ! $this->column instanceof ModelColumn,
                'counts icons(), which only an IconColumn draws.' => array_any($this->summarizers, fn (Summarizer $one): bool => $one instanceof Count && $one->countsIcons),
                'has moneyUsing(), and amounts of several currencies have no sum, average or range: drop the summary, or summarize a column that holds the amounts in one currency.' => $this->currencyUsing !== null
                    && array_any($this->summarizers, fn (Summarizer $one): bool => $one instanceof Sum || $one instanceof Average || $one instanceof Range),
                'shows its text as html() and as markdown(): keep one of the two.' => $this->isHtml && $this->isMarkdown,
                'loads its values after the page, which only a computed column does.' => $this->isLazy && ! $this->column instanceof Computed,
                'has urlUsing() and urlToRelated(): keep one of the two.' => $this->url !== null && $this->linksToRelated,
                'has an action() and withoutClick(): keep one of the two.' => $this->action !== null && $this->isWithoutClick,
                'has openUrlInNewTab() without a URL: call urlUsing().' => $this->opensInNewTab && $this->url === null && ! $this->linksToRelated,
                'has urlToRelated(), which only a column of a relation to one record takes.' => $this->linksToRelated && ! ($this->column instanceof RelatedColumn && array_any([BelongsTo::class, HasOne::class], fn (string $kind): bool => is_a($this->column->relationType() ?? '', $kind, true))),
            ])),
        ];
    }

    /** @internal */
    public function toSchema(CardRole|Absent $card): Schema
    {
        // Digits line up at the end.
        $isNumber = $this->numeric !== null || $this->column instanceof Aggregate && $this->column->picked() === null;
        $this->alignment ??= $isNumber ? Alignment::End : null;

        return new Schema(
            $this->base($card),
            $this->toFormat($this->column, $this->wraps || $this->lineClamp !== null ? true : Absent::Property, $this->rendersHtml()),
            action: $this->actionName ?? Absent::Property,
            default: $this->default ?? Absent::Property,
            description: $this->description?->name() ?? Absent::Property,
            icons: $this->shownIcons($this->column),
            lazy: $this->isLazy ?: Absent::Property,
            openUrlInNewTab: $this->opensInNewTab ?: Absent::Property,
            placeholder: $this->placeholder ?? Absent::Property,
            summarizers: $this->summaries(),
            tooltip: $this->tooltip ?? Absent::Property,
            withoutClick: $this->isWithoutClick ?: Absent::Property,
        );
    }
}
