<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Entries\Entry;
use Halogen\I18n\Translations;
use Halogen\Schema\Absent;
use Halogen\Schema\Component;
use Halogen\Schema\Expr;
use Halogen\Schema\Form as Schema;
use Halogen\Schema\Map;
use Halogen\Schema\OptionModals;
use Halogen\Schema\Status;
use Halogen\Schema\Width;
use Halogen\Support\Responsive;

final class Form
{
    /** @var Map<int>|null */
    private ?Map $columns = null;

    private Width|Absent $maxWidth = Absent::Property;

    private true|Absent $tableOfContents = Absent::Property;

    /** @internal */
    public private(set) ?Expr $disabledWhen = null;

    /**
     * Those that its layouts hold too, in their order.
     *
     * @var list<Field>
     */
    public readonly array $fields;

    /** @param list<Field|FormComponent> $components */
    private function __construct(private readonly array $components)
    {
        foreach ($components as $component) {
            $component->hideWithin(new Shown);
        }
        $this->fields = array_merge([], ...array_map(
            fn (Field|FormComponent $component): array => $component instanceof Field ? [$component] : $component->fields(),
            $components,
        ));
        // An entry of a field's column shows the value to those who see the field.
        foreach (Entry::within($components) as $entry) {
            foreach ($this->fields as $field) {
                if ($entry->column instanceof Column && $field->name() === $entry->name()) {
                    array_map($entry->shown->for(...), $field->abilitiesToSee());
                }
            }
        }
    }

    /** @param list<Field|FormComponent> $components */
    public static function make(array $components): self
    {
        return new self($components);
    }

    /**
     * The form with another component after its own.
     *
     * @internal
     */
    public function with(FormComponent $component): self
    {
        $form = new self([...$this->components, $component]);
        [$form->columns, $form->maxWidth, $form->tableOfContents, $form->disabledWhen] = [$this->columns, $this->maxWidth, $this->tableOfContents, $this->disabledWhen];

        return $form;
    }

    /** @param int|array<string, int> $columns As many columns as fit the container, or how many by its size, as in `['default' => 1, 'md' => 2, 'xl' => 3]`. */
    public function columns(int|array $columns): self
    {
        $this->columns = is_int($columns) ? Responsive::columns($columns) : Responsive::counts($columns);

        return $this;
    }

    public function maxWidth(Width $width): self
    {
        $this->maxWidth = $width;

        return $this;
    }

    /** Lists the sections beside the form, each a link to its place. */
    public function tableOfContents(): self
    {
        $this->tableOfContents = true;

        return $this;
    }

    /**
     * Locks the form while the condition holds over the saved record: the Edit page shows every field read-only, and an
     * update writes none of them. A create page never locks. To tell the user why, override the resource's `formLocked()`.
     */
    public function disabledWhen(Expr $condition): self
    {
        $this->disabledWhen = $condition;

        return $this;
    }

    /**
     * @internal
     *
     * @return Map<int>|null
     */
    public function resolvedColumns(): ?Map
    {
        return $this->columns;
    }

    /** @internal How many components it lays out, those of a layout as one. */
    public function count(): int
    {
        return count($this->components);
    }

    /**
     * Those that its layouts hold too, each before what it holds.
     *
     * @internal
     *
     * @return list<Layout>
     */
    public function layouts(): array
    {
        return self::layoutsOf($this->components);
    }

    /**
     * Those that its layouts hold too.
     *
     * @internal
     *
     * @return list<Entry>
     */
    public function entries(): array
    {
        return Entry::within($this->components);
    }

    /**
     * What the user sees of it, without the form around it.
     *
     * @internal
     *
     * @return list<Component>
     */
    public function draw(ShownForm $form): array
    {
        return $form->draw($this->components);
    }

    /**
     * @internal
     *
     * @param  (Closure(Field, OfferedRecords): OptionModals)|null  $grant  What the user may open beside each choice of related records.
     */
    public function toSchema(ShownForm $form, ?Closure $grant = null): Schema
    {
        if ($grant !== null && ! $form->isLocked) {
            foreach ($form->fields() as $field) {
                if ($field instanceof OpensRecords) {
                    $field->grant($grant);
                }
            }
        }
        $isTranslatable = array_any($form->fields(), fn (Field $field): bool => $field->isTranslatable());
        $components = $this->draw($form);
        $notice = $form->lockReason === null ? [] : $form->draw([Callout::make($form->lockReason)->status(Status::Warning)]);

        return new Schema(
            columns: $this->columns ?? new Map($components === [] ? [] : ['default' => 1, 'md' => 2]),
            components: [...$notice, ...$components],
            locales: ($isTranslatable ? Translations::current()->toSchema() : null) ?? Absent::Property,
            locked: $form->isLocked ?: Absent::Property,
            maxWidth: $this->maxWidth,
            tableOfContents: $this->tableOfContents,
        );
    }

    /**
     * @param  list<Field|FormComponent>  $components
     * @return list<Layout>
     */
    public static function layoutsOf(array $components): array
    {
        return array_merge([], ...array_map(
            fn (Field|FormComponent $component): array => $component instanceof Layout ? [$component, ...self::layoutsOf($component->components())] : [],
            $components,
        ));
    }
}
