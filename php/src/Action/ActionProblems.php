<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Halogen\Action\Page as HeaderPage;
use Halogen\Authorization\AbilityProblems;
use Halogen\DeclarationCheck;
use Halogen\Eloquent\MisplacedColumn;
use Halogen\Form\OptionSettings;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Http\ActionDownloads;
use Halogen\Http\NoRecord;
use Halogen\Http\PageResource;
use Halogen\Http\PanelActionsPage;
use Halogen\Http\RelatedItems;
use Halogen\Http\ResourceActions;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\ResourceProblems;
use Halogen\Runs\ActionQueue;
use Halogen\Schema\Operation;
use Halogen\Stores\StoreProblems;
use Halogen\Support\QueueConnection;
use Halogen\Table\TextColumn;
use Illuminate\Contracts\Container\BindingResolutionException;
use Illuminate\Database\Eloquent\Model;
use LogicException;
use ReflectionMethod;
use TypeError;

/**
 * The actions, where each is placed and what it needs there.
 *
 * @internal
 */
final readonly class ActionProblems
{
    public function __construct(private DeclarationCheck $check) {}

    /** @param \Halogen\Resource<Model> $resource */
    public function actions(Resource $resource): void
    {
        $places = [
            'table() recordActions' => [fn (): BoundActions => $this->check->boundActions->ofRows($resource), [ActionKind::Record, ActionKind::Url]],
            'table() toolbarActions' => [fn (): BoundActions => $this->check->boundActions->ofToolbar($resource), [ActionKind::Bulk, ActionKind::Resource]],
            'indexHeaderActions()' => [fn (): BoundActions => $this->check->boundActions->ofHeader($resource, HeaderPage::Index), [ActionKind::Resource, ActionKind::PageUrl]],
            'createHeaderActions()' => [fn (): BoundActions => $this->check->boundActions->ofHeader($resource, HeaderPage::Create), [ActionKind::Resource, ActionKind::PageUrl]],
            'viewHeaderActions()' => [fn (): BoundActions => $this->check->boundActions->ofHeader($resource, HeaderPage::View), [ActionKind::Record, ActionKind::Resource, ActionKind::Url]],
            'editHeaderActions()' => [fn (): BoundActions => $this->check->boundActions->ofHeader($resource, HeaderPage::Edit), [ActionKind::Record, ActionKind::Resource, ActionKind::Url]],
        ];
        foreach (ResourceProblems::leftOut($resource) as [$page]) {
            unset($places[$page === HeaderPage::Edit ? 'editHeaderActions()' : 'viewHeaderActions()']);
        }
        $bound = [];
        foreach ($places as $place => [$build, $kinds]) {
            $at = DeclarationCheck::at($resource).'::'.($resource instanceof ManagedResource && $place === 'indexHeaderActions()' ? 'headerActions()' : $place);
            $isPage = in_array($place, ['createHeaderActions()', 'editHeaderActions()'], true);
            if ($resource->lens() !== null && ($isPage || $place === 'viewHeaderActions()')) {
                continue;
            }
            if ($resource->isSimple() && $isPage) {
                if ((new ReflectionMethod($resource, rtrim($place, '()')))->getDeclaringClass()->getName() !== Resource::class) {
                    $this->check->problems[] = "{$at}: a simple resource has no such page. Place its actions on the table or in indexHeaderActions().";
                }

                continue;
            }
            try {
                $bound[$place] = $build()->all();
            } catch (LogicException|TypeError|BindingResolutionException $error) {
                $this->check->problems[] = "{$at}: ".MisplacedColumn::reason($error, $resource);

                continue;
            }
            $names = [];
            foreach ($bound[$place] as $action) {
                $this->action($resource, "{$at}: [{$action->name}]", $action, in_array($action->kind, $kinds, true));
                if (in_array($action->name, $names, true)) {
                    $this->check->problems[] = "{$at}: two actions are [{$action->name}]. Give one a name() of its own.";
                }
                $names[] = $action->name;
            }
        }
        $store = $resource->recordStore();
        if ($store !== null && isset($bound['table() recordActions'], $bound['table() toolbarActions'])) {
            array_push($this->check->problems, ...array_map(fn (string $problem): string => DeclarationCheck::at($resource).": {$problem}", StoreProblems::of($resource, $store, array_merge(...array_values($bound)))));
        }
        $deletes = array_column(array_filter(array_map(fn (BoundAction $action) => $action->definition, array_merge([], ...array_values($bound))), fn (object $one): bool => $one instanceof DeleteAction), 'write');
        if (array_any($deletes, fn (?Closure $write): bool => $write != $deletes[0])) {
            $this->check->problems[] = DeclarationCheck::at($resource).': its Delete buttons share one URL, and deleteUsing() differs between them. Give each the same closure, or the resource a deleteRecord().';
        }
        $this->namesOfRecord($resource);
        $save = ['mod+s' => 'saves the form'];
        $handlers = array_map(fn (BoundAction $action): ?string => $action->handler === null ? null : $action->handler::class, $bound['indexHeaderActions()'] ?? []);
        foreach (isset($bound['table() recordActions']) ? array_diff($resource->resolveTable()->emptyStateActions, $handlers) : [] as $class) {
            $this->check->problems[] = DeclarationCheck::at($resource)."::table() emptyStateActions(): {$class} isn't among the list's header actions. Add it to indexHeaderActions() too.";
        }
        $handlers = array_map(fn (BoundAction $action): ?string => $action->handler === null ? null : $action->handler::class, $bound['table() recordActions'] ?? []);
        foreach (isset($bound['table() recordActions']) ? $resource->resolveTable()->columns : [] as $column) {
            $class = $column instanceof TextColumn ? $column->clickAction() : null;
            if ($class !== null && ! in_array($class, $handlers, true)) {
                $this->check->problems[] = DeclarationCheck::at($resource)."::table(): [{$column->name()}] runs {$class}, which isn't among recordActions(). Add it there too.";
            }
        }
        $this->keys(DeclarationCheck::at($resource).": the list's", [...$bound['table() recordActions'] ?? [], ...$bound['indexHeaderActions()'] ?? []], []);
        $this->keys(DeclarationCheck::at($resource).": the create page's", $bound['createHeaderActions()'] ?? [], $save);
        $neighbours = $resource->hasRecordNavigation() && $resource->recordStore() === null ? ['j' => 'opens the next record', 'k' => 'opens the previous record'] : [];
        $this->keys(DeclarationCheck::at($resource).": the View page's", $bound['viewHeaderActions()'] ?? [], $neighbours);
        $this->keys(DeclarationCheck::at($resource).": the edit page's", $bound['editHeaderActions()'] ?? [], [...$save, ...$neighbours]);
    }

    /**
     * A request names an action and no place, so one name on the record is one action.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function namesOfRecord(Resource $resource): void
    {
        $classes = [];
        foreach ([fn (): BoundActions => $this->check->boundActions->ofRows($resource), ...$this->check->boundActions->recordPages($resource)] as $place) {
            try {
                $actions = $place()->all();
            } catch (LogicException|TypeError|BindingResolutionException) {
                // Its place tells of it.
                continue;
            }
            foreach ($actions as $action) {
                if ($action->handler !== null && $action->kind === ActionKind::Record) {
                    $classes[$action->name][$action->handler::class] = true;
                }
            }
        }
        foreach ($classes as $name => $of) {
            if (count($of) > 1) {
                $this->check->problems[] = DeclarationCheck::at($resource).": two actions of its records are [{$name}], ".implode(' and ', array_keys($of)).'. Give one a name() of its own.';
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function action(Resource $resource, string $at, BoundAction $action, bool $isPlaced): void
    {
        if (! $isPlaced) {
            $this->check->problems[] = "{$at} can't run there: it runs on ".match ($action->kind) {
                ActionKind::Record => 'one record, so place it on the rows, or in the header of a record\'s page.',
                ActionKind::Bulk => 'the selected records, so place it in the toolbar.',
                ActionKind::Resource => 'no record, so place it in a page\'s header or in the toolbar.',
                ActionKind::Form => 'a form as the user fills it in, so place it in one of its sections or callouts.',
                default => 'no selection, so place it on the rows or in a page\'s header.',
            };
        }
        $this->check->colors($at, $action->definition);
        if ($action->definition instanceof BuiltinAction) {
            $this->builtin($resource, $at, $action->definition);
        }
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", $action->problems()));
        $own = $action->own();
        if ($own?->isDownload && $resource instanceof PageResource && $resource->page instanceof PanelActionsPage) {
            $this->check->problems[] = "{$at} downloads a file, which an action of a menu can't.";
        }
        $this->check->keepsActionFiles = $this->check->keepsActionFiles || $own?->isDownload && ! ActionDownloads::isLink($resource, $action);
        if ($own !== null && $own->isQueued) {
            $this->check->queued[$at] = $own->timeout ?? ActionQueue::TIMEOUT;
            if ($resource instanceof PageResource && $resource->page instanceof PanelActionsPage) {
                $this->check->problems[] = "{$at} runs on the queue, which an action of a menu can't.";
            }
        }
        $handler = $action->handler;
        if ($handler !== null) {
            $model = $handler instanceof FormAction ? ResourceActions::formModel($resource) : $resource->model();
            $isOfNoPage = $resource instanceof PageResource && $handler instanceof ResourceAction && ! $handler instanceof PageAction;
            if ($handler->model() !== $model || $isOfNoPage) {
                $this->check->problems[] = match (true) {
                    $model !== $resource->model() => "{$at} runs on a form of {$handler->model()}, and the page's data is {$model}.",
                    $resource instanceof PageResource => "{$at} runs on a resource's page, and this page has none: extend PageAction.",
                    default => "{$at} runs on a {$handler->model()}, but the resource's model is {$resource->model()}.",
                };
            }
            $problem = HandleMethod::problem($handler, $action->own()?->input);
            if ($problem !== null) {
                $this->check->problems[] = "{$at} {$problem}";
            }
            $ability = $handler->ability();
            if ($ability !== null) {
                $this->check->abilities->ability($at, $handler instanceof PageAction ? $handler->abilityModel() ?? NoRecord::class : AbilityProblems::gated($resource), $ability, takesRecord: $resource instanceof PageResource ? $resource->givesRecord() && $handler instanceof PageAction && $handler->abilityModel() === $resource->abilityModel() : $action->isOnRecords() || $action->kind === ActionKind::Form);
            }
        }
        if ($action->definition instanceof UrlAction && $action->definition->ability !== null) {
            $of = $action->definition->abilityModel;
            $this->check->abilities->ability($at, $of ?? AbilityProblems::gated($resource), $action->definition->ability, takesRecord: $of === null && ($action->isOnRecords() || $resource instanceof PageResource && $resource->givesRecord()));
        }
        $content = $action->content();
        if ($content !== null) {
            $this->check->entries->entries("{$at}: content()", $resource, $content, isModal: true);
        }
        if ($action->form !== null) {
            $this->check->forms->form($at, $resource, $action->form, isModal: true);
        }
        foreach ($action->fields as $field) {
            if (array_any(OptionSettings::of($field), fn (OptionSettings $settings): bool => $settings->opensTable) && ! $resource instanceof PageResource) {
                $this->check->problems[] = "{$at}: [{$field->name()}] opens a table of its options, which only a field of a resource's form or of a relation manager's does. Drop tableSelect().";
            }
            $this->check->isOfAction = true;
            $this->check->fields->input($resource, "{$at}: ".DeclarationCheck::kindOf($field)." [{$field->name()}]", $action->own()->input ?? NoInput::class, $action->fields, $field);
            $this->check->isOfAction = false;
        }
        foreach ($action->footers as $footer) {
            $this->action($resource, "{$at}: [{$footer->name}]", $footer, $footer->kind === ActionKind::Record);
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function builtin(Resource $resource, string $at, BuiltinAction $action): void
    {
        $ofTrash = in_array($action->builtin(), ['restore', 'force-delete'], true);
        $isNestedList = $resource instanceof ManagedResource && $resource->isNested();
        if ($ofTrash && $isNestedList) {
            // They show on the deleted records alone, which the manager doesn't list.
            return;
        }
        if ($ofTrash && ! $resource->hasTrash()) {
            $this->check->problems[] = "{$at} ".$this->withoutTrash($resource);

            return;
        }
        foreach ($resource instanceof ManagedResource ? [] : ResourceProblems::leftOut($resource) as [, $name, $method]) {
            if ($action->builtin() === $name) {
                $this->check->problems[] = "{$at} opens the page that {$method}() leaves out. Remove one of the two.";
            }
        }
        if ($action instanceof ImpersonateAction) {
            if ($resource instanceof ManagedResource || $resource->model() !== $this->check->impersonated) {
                $this->check->problems[] = "{$at} acts as the user of a row: place it on the resource of the panel's users, in a panel with `impersonation()`.";
            }

            return;
        }
        if ($ofTrash) {
            $this->check->abilities->ability($at, $resource->model(), $action->builtin() === 'restore' ? 'restore' : 'forceDelete', takesRecord: true);
        }
        if ($action instanceof TransferAction) {
            if (($action->builtin() === 'export' ? $resource->resolveExporter() : $resource->resolveImporter()) === null) {
                $this->check->problems[] = "{$at} opens the dialog of ".DeclarationCheck::at($resource)."::{$action->builtin()}(), which gives none.";
            }

            return;
        }
        if ($action instanceof EditAction && $action->write !== null && ! $resource->isSimple()) {
            $this->check->problems[] = "{$at} opens the edit page, whose form saves through the resource. Move saveUsing() to ".DeclarationCheck::at($resource).'::saveRecord().';
        }
        if ($action instanceof ReplicateAction && $action->copied !== []) {
            $repeaters = array_filter(RelatedItems::of($resource->resolveForm()->fields), fn (Repeater|RelatedRecord $list): bool => $list instanceof Repeater && $list->writesOn(Operation::Create));
            foreach ($action->copied as $name) {
                if (! isset($repeaters[$name])) {
                    $this->check->problems[] = "{$at} copies the items of [{$name}], which the create form has no repeater of. Add one, or leave it out of copiedItems().";
                } elseif (in_array($name, $action->excluded, true)) {
                    $this->check->problems[] = "{$at} both copies [{$name}] and leaves it out. Name it in copiedItems() or in excludedAttributes().";
                }
            }
        }
        if ($resource instanceof ManagedResource) {
            $action instanceof ReplicateAction && ! $isNestedList
                ? $this->check->problems[] = "{$at} copies a record through its resource's create. Place it on the related resource's own pages."
                : $this->check->managers->link($at, $resource, $action);
        } elseif (in_array($action::class, [CreateAction::class, AttachAction::class, AssociateAction::class, DetachAction::class, DissociateAction::class, DetachBulkAction::class, DissociateBulkAction::class], true)) {
            $this->check->problems[] = "{$at} works on the records of a relation: place it in a relation manager.";
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function withoutTrash(Resource $resource): string
    {
        return $resource->recordStore() !== null ? 'finds nothing, as a store keeps no deleted record. Remove it.' : ($resource instanceof ManagedResource
            ? 'finds nothing, as a relation manager leaves out the deleted records. Place it on the related resource\'s own table.'
            : "finds nothing, as {$resource->model()} keeps no deleted record. Use SoftDeletes on the model.");
    }

    /**
     * @param  list<BoundAction>  $actions
     * @param  array<string, string>  $taken
     */
    public function keys(string $page, array $actions, array $taken): void
    {
        $bound = [];
        foreach ($actions as $action) {
            foreach ($action->own()->keyBindings ?? [] as $binding) {
                $shortcut = $binding->shortcut();
                $use = $binding->taken() ?? $taken[$shortcut] ?? (isset($bound[$shortcut]) && $bound[$shortcut] !== $action->name ? "runs [{$bound[$shortcut]}]" : null);
                if ($use !== null) {
                    $this->check->problems[] = "{$page} [{$action->name}] binds {$shortcut}, which {$use}. Give it another key.";
                }
                $bound[$shortcut] = $action->name;
            }
        }
    }

    /** What the queued actions and exports need around them. */
    public function queue(bool $hasBell): void
    {
        // Without the bell, no export runs on the queue.
        $this->retries([...$this->check->queued, ...($hasBell ? $this->check->exportTimeouts : [])]);
        if ($this->check->queued === []) {
            return;
        }
        $first = array_key_first($this->check->queued);
        if (! $hasBell) {
            $this->check->problems[] = "{$first} runs on the queue, and tells its user how it ended under the bell: add databaseNotifications() to the panel.";
        }
        if ($this->check->readsTables) {
            $this->check->problems = array_values(array_unique([...$this->check->problems, ...$this->check->transferProblems->batches()]));
        }
    }

    /** @param array<string, int> $timeouts */
    private function retries(array $timeouts): void
    {
        [$connection, $retryAfter] = [QueueConnection::name(), QueueConnection::retryAfter()];
        foreach ($timeouts as $at => $timeout) {
            if ($retryAfter !== null && $timeout >= $retryAfter) {
                $this->check->problems[] = "{$at} may run for {$timeout} seconds, and the queue [{$connection}] takes its job for lost after {$retryAfter}: raise the connection's `retry_after`.";
            }
        }
    }
}
