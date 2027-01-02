<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Files\TakesUploads;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\FormTree;
use Halogen\Form\IconPicker;
use Halogen\Form\ItemForm;
use Halogen\Form\Layout;
use Halogen\Form\ListField;
use Halogen\Form\OptionSettings;
use Halogen\Form\Select;
use Halogen\Form\Step;
use Halogen\Form\TagsInput;
use Halogen\Http\BulkOutcome;
use Halogen\Http\Catalog;
use Halogen\Http\UndoLog;
use Halogen\I18n\Words;
use Halogen\Schema\NavigationBadge;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;
use LogicException;
use ReflectionFunction;
use SensitiveParameter;

/**
 * An action where a resource places it.
 *
 * @internal
 */
final readonly class BoundAction
{
    /** @var list<Field> */
    public array $fields;

    /**
     * @param  Definition<Model, Input>|BuiltinAction|UrlAction  $definition
     * @param  Action<Model, Input>|BulkAction<Model, Input>|BulkCollectionAction<Model, Input>|ResourceAction<Model, Input>|FormAction<Model, Input>|null  $handler
     * @param  Form|null  $form  The modal's.
     * @param  list<self>  $footers
     * @param  self|null  $parent  The action whose modal offers this one.
     */
    public function __construct(
        public string $name,
        public ActionKind $kind,
        public Definition|BuiltinAction|UrlAction $definition,
        public Action|BulkAction|BulkCollectionAction|ResourceAction|FormAction|null $handler = null,
        public ?Form $form = null,
        public array $footers = [],
        public ?self $parent = null,
    ) {
        $this->fields = $form->fields ?? [];
    }

    public function label(): string
    {
        return $this->definition->label ?? ($this->definition instanceof BuiltinAction && ! $this->definition instanceof ImpersonateAction
            ? Catalog::current()->message(($this->definition instanceof TransferAction ? 'table.' : 'actions.').str_replace('-', '_', $this->name))
            : Words::text((new Name($this->name))->label()));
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

        return $footer === null ? null : new self($footer->name, $footer->kind, $footer->definition, $footer->handler, $footer->form, $footer->footers, $this);
    }

    /** The name that a request gives the action, after the one whose modal offers it. */
    public function path(): string
    {
        return $this->parent === null ? $this->name : "{$this->parent->name}.{$this->name}";
    }

    /** Whether a user can upload a file in its modal, which is stored as the action runs. */
    public function takesUploads(): bool
    {
        return in_array($this->kind, [ActionKind::Record, ActionKind::Resource], true) && ! $this->own()?->isDownload;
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

    /** What the modal shows of the record. */
    public function content(): ?Infolist
    {
        $content = $this->own()?->content;

        return $content === null || $this->handler === null ? null : $content(new Columns($this->handler->model()));
    }

    public function isVersioned(): bool
    {
        return $this->own()->isVersioned ?? false;
    }

    /** What to note its changes in, for an action that offers an undo. */
    public function undoLog(): ?UndoLog
    {
        return $this->own()?->isUndoable || $this->definition instanceof DeleteBulkAction ? new UndoLog : null;
    }

    /** Whether a run is in no transaction, and locks no record: it calls a service, or a file streams once the transaction would be over. */
    public function leavesTransactions(): bool
    {
        $own = $this->own();

        return $own !== null && ($own->isDownload || $own->leavesTransactions);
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
     * The answer of a run, whose values to reveal the definition has to declare.
     *
     * @template TAnswer of BulkOutcome|ActionResult|null
     *
     * @param  TAnswer  $answer
     * @return TAnswer
     */
    public function answered(BulkOutcome|ActionResult|null $answer): BulkOutcome|ActionResult|null
    {
        return ! $answer instanceof ActionResult || $answer->revealed === null || $this->own()?->isRevealing
            ? $answer
            : throw new LogicException("[{$this->name}] answered with values to reveal: call reveals() in its definition.");
    }

    /**
     * What keeps the action from its place or from a run, for the boot check.
     *
     * @return list<string>
     */
    public function problems(): array
    {
        $own = $this->own();
        $isRecordless = ! $this->isOnRecords() && $this->kind !== ActionKind::Form;
        $asksRecord = fn (?Closure $closure): bool => $closure !== null && (new ReflectionFunction($closure))->getNumberOfRequiredParameters() > 0;
        $problems = [
            'is no ID for an address: name() it with lowercase letters, digits and hyphens.' => $own?->name !== null && preg_match('/^[a-z0-9]+(?:-[a-z0-9]+)*$/D', $own->name) !== 1,
            'has no URL: name it with url() or urlUsing().' => $this->definition instanceof UrlAction && $this->definition->url === null,
            'runs on no record, and the closure of its visibleUsing(), disabledUsing(), badge or URL takes one. Drop the parameter.' => $isRecordless && ($asksRecord($this->definition->visible)
                || $asksRecord($own?->disabled) || $asksRecord($this->pageBadge())
                || $this->definition instanceof UrlAction && $asksRecord($this->definition->url)),
            'can\'t download a file: it runs on each record by itself. Extend BulkCollectionAction, which makes one file of the selection.' => $own?->isDownload && $this->handler instanceof BulkAction,
            'can\'t reveal values: it runs on each record by itself. Extend BulkCollectionAction, which answers once for the selection.' => $own?->isRevealing && $this->handler instanceof BulkAction,
            'reveals() values, which only the page that ran it shows: drop that, or its queued(), downloads() and openable().' => $own?->isRevealing && ($own->isQueued || $own->isDownload),
            'takes files, which an action on one record or on none can, and one that downloads can\'t.' => ! $this->takesUploads()
                && array_any(iterator_to_array(FormTree::declared($this->fields)), fn (Field $field): bool => $field instanceof TakesUploads && $field->takesFiles()),
            'has a timeout() or withoutOverlapping(), which a run on the queue alone has: call queued().' => $own !== null && ! $own->isQueued && ($own->timeout !== null || $own->isExclusive),
            'runs on the queue, after the request: it can\'t take an upload, change its row at once or be undoable().' => $own !== null && $own->isQueued
                && ($own->isUndoable || $own->optimistic !== null || $own->optimisticOf !== null || array_any(iterator_to_array(FormTree::declared($this->fields)), fn (Field $field): bool => $field instanceof TakesUploads && $field->takesFiles())),
            'has rateLimitedNotificationUsing() and no limit to go over: call rateLimit().' => $own?->rateLimitedNotification !== null && $own->rateLimit === null,
            'can\'t be atomic(), which writes every record of a bulk action or none, and this runs once: remove it.' => $own?->isAtomic && ! $this->handler instanceof BulkAction,
            'is atomic(), so it runs in a transaction: remove its withoutDatabaseTransactions().' => $own?->isAtomic && $own->leavesTransactions,
            'runs in no transaction already: remove its withoutDatabaseTransactions().' => $own?->leavesTransactions && ! $this->isOnRecords(),
            'is undoable(), which takes the change of a record back: it runs on none, or answers with a file.' => $own?->isUndoable && ($isRecordless || $own->isDownload),
            'has requiresVersion(), and runs on no record: remove it.' => $isRecordless && $this->isVersioned(),
            'reads its modal from one record, and runs on none, or on many.' => $this->kind !== ActionKind::Record
                && ($own?->fill !== null || $own?->modalHeadingOf !== null || $own?->modalDescriptionOf !== null || $own?->content !== null || $this->footers !== []),
            'reads the ticked rows with accessSelectedRecords(), which a record\'s action alone can.' => $own?->selected !== null && $this->kind !== ActionKind::Record,
            'runs on the form as the user fills it in: keep slideOver(), its modal\'s closures, its version, download, revealed values, undo, footer, key bindings, count and row patch out of its definition.' => $this->kind === ActionKind::Form
                && $own !== null && ! $own->isOfForm(),
            'runs on the form, and its modal works in the browser alone: none of its fields searches its options, uploads files, as an editor with attachments does, has an afterStateUpdated() or asks a policy, and none of its steps has an afterValidation(). Ask for such a value on the form itself.' => $this->kind === ActionKind::Form
                && (array_any(iterator_to_array(FormTree::declared($this->fields)), self::asksServer(...))
                    || array_any($this->form?->layouts() ?? [], self::layoutAsksServer(...))),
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
        if ($own?->input !== null) {
            array_push($messages, ...InputClass::problems($own->input, $this->fields, $this->selectedField()));
        }

        return $messages;
    }

    /** Whether the field asks the panel or a policy for something while the user fills it in. */
    private static function asksServer(Field $field): bool
    {
        return $field->afterStateUpdated !== null || $field->abilities !== [] || $field->editableAbility !== null
            || $field instanceof TakesUploads && $field->takesFiles()
            || $field instanceof Select && $field->findsOptions()
            || $field instanceof IconPicker
            || $field instanceof TagsInput && $field->newTagsAbility !== null
            || OptionSettings::of($field) !== []
            || $field instanceof ListField && array_any($field->itemForms(), fn (ItemForm $item): bool => array_any($item->form->layouts(), self::layoutAsksServer(...)));
    }

    private static function layoutAsksServer(Layout $layout): bool
    {
        return $layout->shown->abilities !== [] || $layout instanceof Step && $layout->afterValidation !== null;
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
