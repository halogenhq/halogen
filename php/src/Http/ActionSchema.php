<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\BoundGroup;
use Halogen\Action\BuiltinAction;
use Halogen\Action\ClientAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\ImpersonateAction;
use Halogen\Action\Item;
use Halogen\Action\KeyBinding;
use Halogen\Action\LinkAction;
use Halogen\Action\Modal;
use Halogen\Action\Page;
use Halogen\Action\SaveSectionAction;
use Halogen\Action\TransferAction;
use Halogen\Action\UrlAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\RecordsSelect;
use Halogen\Form\ShownForm;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Action;
use Halogen\Schema\ActionGroup;
use Halogen\Schema\ActionItem;
use Halogen\Schema\Color;
use Halogen\Schema\Component;
use Halogen\Schema\FormAction;
use Halogen\Schema\Icon;
use Halogen\Schema\IconElement;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\SectionAction;
use Halogen\Schema\SelectOption;
use Halogen\Schema\Width;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Eloquent\Model;

/**
 * Actions as the wire describes them, with the fields of their modals that the user sees.
 *
 * @internal
 */
#[Scoped]
final readonly class ActionSchema
{
    public function __construct(private ResourceAccess $access, private FormAccess $fields, private ResourceActions $actions, private RecordForm $form, private FormChoices $choices) {}

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @return list<ActionItem>
     */
    public function of(Resource $resource, BoundActions $actions): array
    {
        return $this->items($resource, $actions->items);
    }

    /**
     * The actions of a page's header that the user sees, which are those with a state.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Map<RecordActionState>  $states
     * @return list<ActionItem>
     */
    public function header(Resource $resource, BoundActions $actions, Map $states): array
    {
        return $this->items($resource, self::withState($actions->items, $states));
    }

    /**
     * @param  list<BoundAction|BoundGroup>  $items
     * @param  Map<RecordActionState>  $states
     * @return list<BoundAction|BoundGroup>
     */
    private static function withState(array $items, Map $states): array
    {
        $kept = [];
        foreach ($items as $item) {
            if ($item instanceof BoundAction) {
                array_push($kept, ...(isset($states->entries[$item->name]) ? [$item] : []));
            } elseif (($held = self::withState($item->items, $states)) !== []) {
                $kept[] = new BoundGroup($item->group, $held);
            }
        }

        return $kept;
    }

    /**
     * What the user sees of a form that runs its layouts' actions.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  list<Field>  $fields  Those that the user sees.
     */
    public function form(Resource $resource, array $fields, ?Model $record): ShownForm
    {
        return $this->access->form($resource, $fields, $record, fn (array $actions): array => $this->drawn($resource, $actions));
    }

    /**
     * What the user sees of the form that would save the record. A locked one runs no action.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $fields  Those that the user sees.
     */
    public function editForm(Resource $resource, array $fields, Model $record): ShownForm
    {
        return $this->form->isLocked($resource, $record)
            ? $this->access->form($resource, $fields, $record, isLocked: true, lockReason: $resource->formLocked($record))
            : $this->form($resource, $fields, $record);
    }

    /**
     * A layout's actions.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  list<Item|class-string<HasDefinition<*, *>>>  $items
     * @return list<FormAction|SectionAction>
     */
    public function drawn(Resource $resource, array $items): array
    {
        return array_merge([], ...array_map(
            fn (Item|string $item): array => match (true) {
                $item instanceof SaveSectionAction => [SectionAction::SaveSection],
                $item instanceof ClientAction => [$item->toSchema()],
                default => array_map(fn (BoundAction $action): FormAction => new FormAction($this->action($resource, $action)), $this->actions->inLayout($resource, [$item])->all()),
            },
            $items,
        ));
    }

    /** @param \Halogen\Resource<*> $resource */
    public function one(Resource $resource, BoundAction $action): Action
    {
        return $this->action($resource, $action);
    }

    /**
     * Those that the user may run, for a place that has no states to say so.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @return list<ActionItem>
     */
    public function offered(Resource $resource, BoundActions $actions): array
    {
        $offered = array_filter($actions->all(), fn (BoundAction $action): bool => $action->isVisible(null) && ! $action->isDisabled(null) && $this->access->answers($resource, $action, null)->allowed());

        return $this->items($resource, array_values($offered));
    }

    /**
     * What a manager offers over its table, in the order that its header names.
     *
     * @param  Map<RecordActionState>  $states  Those of the owner's actions.
     * @return list<ActionItem>
     */
    public function ofManager(ManagedResource $resource, Map $states): array
    {
        $owners = $this->actions->ofOwner($resource);
        $drawn = [];
        foreach ([...$this->offered($resource, $this->actions->ofHeader($resource, Page::Index)), ...$this->header($resource->holder, $owners, $states)] as $item) {
            if ($item instanceof Action) {
                $drawn[$item->name] = $item;
            }
        }
        $named = array_map(fn (BoundAction $action): string => $action->name, $owners->all());
        $header = [];
        foreach ($resource->registered->headerActions() as $item) {
            $name = $item instanceof BuiltinAction ? $item->builtin() : (string) array_shift($named);
            if (isset($drawn[$name])) {
                $header[$name] = $drawn[$name];
            }
        }

        // Those that the header leaves unnamed, such as an import, come last.
        return array_values([...$header, ...$drawn]);
    }

    /**
     * The fields of an action's modal that the user sees, which are the only ones that a run reads. One that they may not
     * change is read-only.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @return list<Field>
     */
    public function fields(Resource $resource, BoundAction $action): array
    {
        $fields = $resource instanceof ManagedResource && $action->definition instanceof LinkAction ? $resource->linkFields($action->definition) : $action->fields;

        return $this->fields->seen($resource, $fields, null);
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  list<BoundAction|BoundGroup>  $items
     * @return list<ActionItem>
     */
    private function items(Resource $resource, array $items): array
    {
        return array_map(fn (BoundAction|BoundGroup $item): ActionItem => $item instanceof BoundGroup ? $this->group($resource, $item) : $this->action($resource, $item), $items);
    }

    /** @param \Halogen\Resource<*> $resource */
    private function group(Resource $resource, BoundGroup $bound): ActionGroup
    {
        $group = $bound->group;

        return new ActionGroup(
            $this->items($resource, $bound->items),
            badge: $group->countBadge ?? Absent::Property,
            buttonGroup: $group->isButtonGroup ?: Absent::Property,
            color: $group->color ?? Absent::Property,
            dropdownPlacement: $group->dropdownPlacement ?? Absent::Property,
            icon: $group->icon ?? Absent::Property,
            iconPosition: $group->iconPosition ?? Absent::Property,
            label: $group->label ?? Absent::Property,
            labeledFrom: $group->labeledFrom ?? Absent::Property,
            maxHeight: $group->maxHeight ?? Absent::Property,
            outlined: $group->isOutlined ?: Absent::Property,
            size: $group->size ?? Absent::Property,
            tooltip: $group->tooltip ?? Absent::Property,
            view: $group->view ?? Absent::Property,
        );
    }

    /**
     * What the dialog of an export or an import asks for.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @return list<Component>|Absent
     */
    public function options(Resource $resource, ?BoundAction $options): array|Absent
    {
        return $options === null ? Absent::Property : ($this->modal($resource, $options, $this->fields($resource, $options)) ?: Absent::Property);
    }

    /**
     * What names the choices that the options of an export's or an import's dialog start with.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @return Map<Map<list<IconElement>>|list<SelectOption>|string>|Absent
     */
    public function optionLabels(Resource $resource, ?BoundAction $options): Map|Absent
    {
        return $options === null ? Absent::Property : $this->startingLabels($this->fields($resource, $options));
    }

    /**
     * @param  list<Field>  $fields  Those that the user sees.
     * @return Map<Map<list<IconElement>>|list<SelectOption>|string>|Absent
     */
    private function startingLabels(array $fields): Map|Absent
    {
        $labels = $this->form->optionLabels($fields, null, Operation::Create);

        return $labels->entries === [] ? Absent::Property : $labels;
    }

    /**
     * What the user sees of the action's modal.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  list<Field>  $fields  Those that the user sees.
     * @return list<Component>
     */
    private function modal(Resource $resource, BoundAction $bound, array $fields): array
    {
        $form = $this->access->form($resource, $fields, null);
        if ($resource instanceof ManagedResource && $bound->definition instanceof LinkAction) {
            $records = $form->draw(array_values(array_filter($fields, fn (Field $field): bool => $field instanceof RecordsSelect)));

            return $records === [] ? [] : [...$records, ...$resource->registered->manager->joinRowForm()?->draw($form, $this->choices->grant()) ?? []];
        }

        return $bound->form?->draw($form, $this->choices->grant()) ?? [];
    }

    /** @param \Halogen\Resource<*> $resource */
    private function action(Resource $resource, BoundAction $bound, bool $isFooter = false): Action
    {
        $shown = $bound->definition;
        $modal = $shown instanceof Modal ? $shown : null;
        $own = $bound->own();
        [$icon, $isDestroying, $isConfirmed] = match (true) {
            ! $shown instanceof BuiltinAction => [null, false, $own->isConfirmed ?? false],
            $bound->name === 'delete' => [Icon::Trash, true, ! $this->access->keepsDeleted($resource)],
            $bound->name === 'force-delete' => [Icon::Trash, true, true],
            $bound->name === 'restore' => [Icon::RotateCcw, false, false],
            $bound->name === 'replicate' => [Icon::Copy, false, true],
            $shown instanceof ImpersonateAction => [Icon::VenetianMask, false, false],
            $bound->name === 'edit' => [Icon::Pencil, false, false],
            $bound->name === 'create' => [Icon::Plus, false, false],
            $shown instanceof TransferAction => [null, false, false],
            $shown instanceof LinkAction => [Icon::Link, false, false],
            $bound->name === 'detach', $bound->name === 'dissociate' => [Icon::LinkOff, true, true],
            default => [Icon::Eye, false, false],
        };
        $fields = $this->fields($resource, $bound);
        $components = $this->modal($resource, $bound, $fields);
        $isFilled = $bound->fields !== [] || $own?->content !== null || $bound->footers !== [];

        return new Action(
            $bound->isBuiltin('create') && $shown->label === null ? Catalog::current()->message('resources.actions.new', ['label' => $resource->modelLabel()]) : $bound->label(),
            $bound->name,
            requiresConfirmation: $isConfirmed,
            badge: $shown->countBadge ?? Absent::Property,
            color: $shown->color ?? ($isDestroying ? Color::Danger : Absent::Property),
            countBadge: $bound->pageBadge() !== null ? true : Absent::Property,
            deselectRecordsAfterCompletion: $own?->isDeselecting || $shown instanceof BuiltinAction && $bound->kind === ActionKind::Bulk ? true : Absent::Property,
            extraFooterActions: $bound->footers === [] ? Absent::Property : array_map(fn (BoundAction $footer): Action => $this->action($resource, $footer, isFooter: true), $bound->footers),
            icon: $shown->icon ?? $icon ?? Absent::Property,
            iconPosition: $shown->iconPosition ?? Absent::Property,
            inModal: $shown instanceof ViewAction && $shown->isInModal ? true : Absent::Property,
            keyBindings: $own === null || $own->keyBindings === [] ? Absent::Property : KeyBinding::written($own->keyBindings),
            labeledFrom: $shown->labeledFrom ?? Absent::Property,
            modalContent: $bound->content()?->toSchema($this->access->form($resource, [], null)) ?? Absent::Property,
            modalDescription: $modal->modalDescription ?? Absent::Property,
            modalHeading: $modal->modalHeading ?? Absent::Property,
            modalIcon: $modal->modalIcon ?? Absent::Property,
            modalIconColor: $modal->modalIconColor ?? Absent::Property,
            modalSubmitActionLabel: $modal->modalSubmitActionLabel ?? Absent::Property,
            modalWidth: $modal->modalWidth ?? match (true) {
                $modal?->isSlideOver, $isConfirmed && ! $isFilled => Width::Md,
                $isFilled => Width::TwoXl,
                default => Absent::Property,
            },
            openUrlInNewTab: $shown instanceof UrlAction && $shown->opensInNewTab ? true : Absent::Property,
            optimistic: $own?->optimistic === null ? Absent::Property : new Map(($own->optimistic)(new Columns($resource->model()))->values),
            optionLabels: $this->startingLabels($fields),
            outlined: $shown->isOutlined ?: Absent::Property,
            queued: $own?->isQueued ? true : Absent::Property,
            recordModal: $isFooter || $bound->footers !== [] || $own?->fill !== null || $own?->modalHeadingOf !== null || $own?->modalDescriptionOf !== null || $own?->content !== null ? true : Absent::Property,
            requiresPasswordConfirmation: $own?->isPasswordConfirmed ? true : Absent::Property,
            requiresVersion: $bound->isVersioned() ? true : Absent::Property,
            resourceAction: (! $shown instanceof BuiltinAction || $shown instanceof TransferAction) && in_array($bound->kind, [ActionKind::Resource, ActionKind::PageUrl], true) ? true : Absent::Property,
            schema: $components === [] ? Absent::Property : $components,
            selectedRecordsField: $bound->selectedField() ?? Absent::Property,
            size: $shown->size ?? Absent::Property,
            slideOver: $modal?->isSlideOver ? true : Absent::Property,
            tooltip: $shown->tooltip ?? Absent::Property,
            view: $shown->view ?? Absent::Property,
            withoutClosingByClickingAway: $modal !== null && ! $modal->isClosedByClickingAway ? true : Absent::Property,
        );
    }
}
