<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Http\Catalog;
use Halogen\Schema\NavigationBadge;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;
use ReflectionFunction;
use SensitiveParameter;

/**
 * An action where a resource places it.
 *
 * @internal
 */
final readonly class BoundAction
{
    /**
     * @param  Definition<Model, Input>|BuiltinAction|UrlAction  $definition
     * @param  Action<Model, Input>|BulkAction<Model, Input>|BulkCollectionAction<Model, Input>|ResourceAction<Model, Input>|null  $handler
     * @param  list<Field>  $fields
     * @param  list<self>  $footers
     * @param  self|null  $parent  The action whose modal offers this one.
     */
    public function __construct(
        public string $name,
        public ActionKind $kind,
        public Definition|BuiltinAction|UrlAction $definition,
        public Action|BulkAction|BulkCollectionAction|ResourceAction|null $handler = null,
        public array $fields = [],
        public array $footers = [],
        public ?self $parent = null,
    ) {}

    public function label(): string
    {
        return $this->definition->label ?? ($this->definition instanceof BuiltinAction
            ? Catalog::current()->message("actions.{$this->name}")
            : (new Name($this->name))->label());
    }

    /**
     * What the host defined, for an action of its own.
     *
     * @return Definition<Model, Input>|null
     */
    public function own(): ?Definition
    {
        return $this->definition instanceof Definition ? $this->definition : null;
    }

    public function footer(string $name): ?self
    {
        $footer = array_find($this->footers, fn (self $footer): bool => $footer->name === $name);

        return $footer === null ? null : new self($footer->name, $footer->kind, $footer->definition, $footer->handler, $footer->fields, $footer->footers, $this);
    }

    /** @param array<string, mixed> $values */
    public function input(#[SensitiveParameter] array $values): Input
    {
        $input = $this->own()?->input;

        return $input === null ? new NoInput : InputClass::make($input, $values);
    }

    /** The parameter of the input that takes the keys of the ticked rows. */
    public function selectedField(): ?string
    {
        $own = $this->own();

        return $own?->selected === null || $own->input === null ? null : ($own->selected)(new Columns($own->input))->name();
    }

    public function isVersioned(): bool
    {
        return $this->own()->isVersioned ?? false;
    }

    public function isBuiltin(string $name): bool
    {
        return $this->definition instanceof BuiltinAction && $this->name === $name;
    }

    public function isOnRecords(): bool
    {
        return in_array($this->kind, [ActionKind::Record, ActionKind::Bulk, ActionKind::Url], true);
    }

    public function isVisible(?Model $record): bool
    {
        return $this->definition->visible === null || self::ask($this->definition->visible, $record);
    }

    public function isDisabled(?Model $record): bool
    {
        $disabled = $this->own()?->disabled;

        return $disabled !== null && self::ask($disabled, $record);
    }

    /**
     * What keeps the action from its place or from a run, for the boot check.
     *
     * @return list<string>
     */
    public function problems(): array
    {
        $own = $this->own();
        $isRecordless = ! $this->isOnRecords();
        $asksRecord = fn (?Closure $closure): bool => $closure !== null && (new ReflectionFunction($closure))->getNumberOfRequiredParameters() > 0;
        $problems = [
            'has no URL: name it with url() or urlUsing().' => $this->definition instanceof UrlAction && $this->definition->url === null,
            'runs on no record, and its closure takes one.' => $isRecordless && ($asksRecord($this->definition->visible)
                || $asksRecord($own?->disabled) || $asksRecord($this->pageBadge())
                || $this->definition instanceof UrlAction && $asksRecord($this->definition->url)),
            'can\'t download a file: one record\'s action alone can.' => $own?->isDownload && $this->kind !== ActionKind::Record,
            'can\'t be atomic(): it runs once.' => $own?->isAtomic && ! $this->handler instanceof BulkAction,
            'has requiresVersion(), and runs on no record.' => $isRecordless && $this->isVersioned(),
            'reads its modal from one record, and runs on none, or on many.' => $this->kind !== ActionKind::Record
                && ($own?->fill !== null || $own?->modalHeadingOf !== null || $own?->modalDescriptionOf !== null || $this->footers !== []),
            'reads the ticked rows with accessSelectedRecords(), which a record\'s action alone can.' => $own?->selected !== null && $this->kind !== ActionKind::Record,
            'patches each row by its record with optimisticUsing(), which a bulk action can\'t: call optimistic().' => $this->kind !== ActionKind::Record && $own?->optimisticOf !== null,
        ];
        $messages = array_keys(array_filter($problems));
        foreach ($this->footers as $footer) {
            if (! $footer->handler instanceof FooterAction) {
                $messages[] = "has the footer action [{$footer->name}], which needs to implement FooterAction.";
            }
            if ($footer->own()?->footerActions !== []) {
                $messages[] = "has the footer action [{$footer->name}], whose own modal can offer none.";
            }
        }
        foreach ($this->fields as $field) {
            if ($field->isUnique) {
                $messages[] = "has the field [{$field->name()}], which can't be unique(): the action may write anything.";
            }
        }
        if ($own?->input !== null) {
            array_push($messages, ...InputClass::problems($own->input, $this->fields, $this->selectedField()));
        }

        return $messages;
    }

    /** The badge that an action on no record reads once its page shows. */
    public function pageBadge(): ?Closure
    {
        return $this->isOnRecords() || $this->definition instanceof BuiltinAction ? null : $this->definition->badgeOf;
    }

    public function badge(): ?NavigationBadge
    {
        $read = $this->pageBadge();
        $badge = $read === null ? null : $read();

        return $badge instanceof NavigationBadge ? $badge : null;
    }

    private static function ask(Closure $condition, ?Model $record): bool
    {
        return ($record === null ? $condition() : $condition($record)) === true;
    }
}
