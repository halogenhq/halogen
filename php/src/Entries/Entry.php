<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\Input;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\Field;
use Halogen\Form\FormComponent;
use Halogen\Form\Layout;
use Halogen\Form\Shown;
use Halogen\Form\ShownForm;
use Halogen\Form\TakesPlace;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\Alignment;
use Halogen\Schema\Color;
use Halogen\Schema\Component;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\EntryBase;
use Halogen\Schema\EntryState;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Table\Computed;
use Halogen\Widgets\ListUrl;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Database\Eloquent\Model;

/** A value of the record, which nobody edits, in an infolist or in a form. */
abstract class Entry implements FormComponent
{
    use TakesPlace;

    /** @internal */
    public private(set) Shown $shown {
        get => $this->shown ??= new Shown;
    }

    /** @internal */
    public private(set) ?Closure $url = null;

    /** @internal */
    public protected(set) ?Closure $colorOnRecord = null;

    /** @internal */
    public protected(set) ?Closure $iconOnRecord = null;

    /** @internal */
    public private(set) ?Closure $tooltipOnRecord = null;

    /**
     * @internal
     *
     * @var UrlAction|class-string<Action<*, *>>|null
     */
    public private(set) UrlAction|string|null $suffixAction = null;

    /**
     * @internal
     *
     * @var list<TextEntry> Those of its name in the same form or infolist that render Markdown or HTML, itself among them.
     */
    public private(set) array $renderers = [];

    private ?string $label = null;

    private bool $hasHiddenLabel = false;

    private bool $hasInlineLabel = false;

    private ?string $placeholder = null;

    private ?string $helperText = null;

    private ?string $tooltip = null;

    private ?Alignment $alignment = null;

    private bool $opensInNewTab = false;

    /** @param ModelColumn<*, mixed>|RelatedColumn<*, mixed>|Relation<*>|Aggregate|Computed|RelatedTrend $column */
    final protected function __construct(public readonly ModelColumn|RelatedColumn|Relation|Aggregate|Computed|RelatedTrend $column) {}

    /** @return list<ValueKind> */
    abstract public function accepts(): array;

    /** @internal */
    abstract protected function draw(EntryBase $base, ShownForm $form): Component;

    /**
     * What the entry's setters contradict, for the boot check.
     *
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        return $this->opensInNewTab && $this->url === null ? ['has openUrlInNewTab() without a URL: call urlUsing().'] : [];
    }

    /**
     * The entries of one name share its value, so each knows those that render it.
     *
     * @internal
     *
     * @param  list<self>  $entries  All of a form or an infolist.
     */
    public static function share(array $entries): void
    {
        $renderers = array_values(array_filter($entries, fn (self $entry): bool => $entry instanceof TextEntry && $entry->rendersHtml()));
        foreach ($entries as $entry) {
            $entry->renderers = array_values(array_filter($renderers, fn (TextEntry $renderer): bool => $renderer->name() === $entry->name()));
        }
    }

    /**
     * What renders its value as HTML on the operation's page, or on any without one: the last of several, or null for a value that shows as it is.
     *
     * @internal
     */
    public function renderer(?Operation $operation): ?TextEntry
    {
        return array_last(array_filter($this->renderers, fn (TextEntry $renderer): bool => $operation === null || ! in_array($operation, $renderer->shown->hiddenOn, true)));
    }

    /** The key of its value in the record, where `author__name` is the author's name. */
    public function name(): string
    {
        return $this->column instanceof RelatedColumn ? "{$this->column->relation()}__{$this->column->name()}" : $this->column->name();
    }

    /** Replaces the label that the column's name gives. */
    public function label(string $label): static
    {
        $this->label = $label;

        return $this;
    }

    /** Reads the label out to screen readers alone. */
    public function hiddenLabel(): static
    {
        $this->hasHiddenLabel = true;

        return $this;
    }

    /** Puts the label beside the value rather than above it. */
    public function inlineLabel(): static
    {
        $this->hasInlineLabel = true;

        return $this;
    }

    /** What an empty value shows. */
    public function placeholder(string $placeholder): static
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    public function helperText(string $text): static
    {
        $this->helperText = $text;

        return $this;
    }

    public function tooltip(string $tooltip): static
    {
        $this->tooltip = $tooltip;

        return $this;
    }

    /**
     * What the record's value shows on hover and focus, or null for the entry's own.
     *
     * @template TRecord of object
     *
     * @param  Closure(TRecord): (string|null)  $tooltip
     */
    public function tooltipUsing(Closure $tooltip): static
    {
        $this->tooltipOnRecord = $tooltip;

        return $this;
    }

    public function alignment(Alignment $alignment): static
    {
        $this->alignment = $alignment;

        return $this;
    }

    /**
     * Links the value to the URL, unless it is null or its scheme is none of http, https, mailto and tel.
     *
     * @template TRecord of object
     *
     * @param  Closure(TRecord): (string|ListUrl<*>|null)  $url
     */
    public function urlUsing(Closure $url): static
    {
        $this->url = $url;

        return $this;
    }

    public function openUrlInNewTab(): static
    {
        $this->opensInNewTab = true;

        return $this;
    }

    /** Leaves the entry and its value out for a user whom the policy's method refuses. */
    public function visibleFor(string $ability): static
    {
        $this->shown->for($ability);

        return $this;
    }

    /**
     * Leaves the entry and its value out of a record that the closure doesn't return true for. An infolist's entry alone takes it.
     *
     * @template TRecord of object
     *
     * @param  Closure(TRecord): bool  $visible
     */
    public function visibleUsing(Closure $visible): static
    {
        $this->shown->if($visible);

        return $this;
    }

    public function hiddenOn(Operation ...$operations): static
    {
        $this->shown->hideOn(...$operations);

        return $this;
    }

    /** Shows the entry on these pages alone. */
    public function visibleOn(Operation ...$operations): static
    {
        return $this->hiddenOn(...array_filter(Operation::cases(), fn (Operation $operation): bool => ! in_array($operation, $operations, true)));
    }

    /**
     * Shows one of the resource's record actions after the value, or a link of its own. An infolist's entry alone takes it.
     *
     * @param  UrlAction|class-string<Action<*, *>>  $action
     */
    public function suffixAction(UrlAction|string $action): static
    {
        $this->suffixAction = $action;

        return $this;
    }

    /** @internal What its closures give the record, or null for nothing. */
    final public function onRecord(Model|Input $record): ?EntryState
    {
        [$color, $icon, $tooltip] = array_map(fn (?Closure $of): mixed => $of === null ? null : $of($record), [$this->colorOnRecord, $this->iconOnRecord, $this->tooltipOnRecord]);
        $state = new EntryState(
            $color instanceof Color || $color instanceof CustomColor ? $color : Absent::Property,
            $icon instanceof Icon || $icon instanceof CustomIcon ? $icon : Absent::Property,
            is_string($tooltip) && $tooltip !== '' ? $tooltip : Absent::Property,
        );

        return $state == new EntryState ? null : $state;
    }

    /** @internal */
    final public function resolvedLabel(): string
    {
        return $this->label ?? Words::column($this->column instanceof RelatedColumn ? $this->column->relation() : $this->column->name());
    }

    /** @internal */
    final public function fields(): array
    {
        return [];
    }

    /** @internal */
    final public function hideWithin(Shown $outer): void
    {
        $this->shown->within($outer);
    }

    /** @internal */
    final public function isSeen(ShownForm $form): bool
    {
        return $form->shows($this->shown);
    }

    /** @internal */
    final public function toSchema(ShownForm $form): ?Component
    {
        return $this->isSeen($form) ? $this->draw(new EntryBase(
            label: $this->resolvedLabel(),
            name: $this->name(),
            alignment: $this->alignment ?? Absent::Property,
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            helperText: $this->helperText ?? Absent::Property,
            hiddenLabel: $this->hasHiddenLabel ?: Absent::Property,
            hiddenOn: $this->shown->hiddenOn ?: Absent::Property,
            inlineLabel: $this->hasInlineLabel ?: Absent::Property,
            openUrlInNewTab: $this->opensInNewTab ?: Absent::Property,
            placeholder: $this->placeholder ?? Absent::Property,
            suffixAction: $form->suffix($this),
            tooltip: $this->tooltip ?? Absent::Property,
        ), $form) : null;
    }

    /**
     * The entries among the components, those that their layouts hold too.
     *
     * @internal
     *
     * @param  list<Field|FormComponent>  $components
     * @return list<self>
     */
    public static function within(array $components): array
    {
        return array_merge([], ...array_map(fn (Field|FormComponent $component): array => match (true) {
            $component instanceof self => [$component],
            $component instanceof Layout => self::within($component->components()),
            default => [],
        }, $components));
    }
}
