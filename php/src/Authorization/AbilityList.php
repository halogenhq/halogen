<?php

declare(strict_types=1);

namespace Halogen\Authorization;

use Halogen\Action\BoundAction;
use Halogen\Action\PageAction;
use Halogen\Action\UrlAction;
use Halogen\Assistant\OfferedWidget;
use Halogen\Dashboard;
use Halogen\Entries\Entry;
use Halogen\Entries\Infolist;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Form\TagsInput;
use Halogen\FormPage;
use Halogen\HookComponent;
use Halogen\Http\MemberRecord;
use Halogen\Http\PageResource;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\SourceResource;
use Halogen\Navigation\MenuItem;
use Halogen\Navigation\NavigationItem;
use Halogen\Page;
use Halogen\PanelDefinition;
use Halogen\Relations\NestedManager;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Table\FormFilter;
use Halogen\Widgets\Placement;
use Halogen\Widgets\WidgetProps;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;

/**
 * Collects each ability that a panel's parts ask for, with what it protects, in the panel's order.
 *
 * @internal
 */
final class AbilityList
{
    /** @var list<PanelAbility> */
    private array $listed = [];

    /** @var array<string, list<string>> */
    private array $actionNames = [];

    /** @var array{AbilitySubject, string|null, string} */
    private array $under;

    private readonly ResourceActions $actions;

    /** @param array<\Halogen\Resource<Model>> $resources As `PanelResources` builds them. */
    public function __construct(
        private readonly PanelDefinition $panel,
        private readonly array $resources,
        private readonly AbilityNames $names,
        private readonly RelationManagers $managers,
        Container $container,
        Gate $gate,
    ) {
        $this->under = [AbilitySubject::Panel, null, $panel->brand()];
        // The policies' answers for the current user would leave some out.
        $this->actions = new ResourceActions($container, ResourceAccess::open($gate));
    }

    /** @return list<PanelAbility> */
    public function all(): array
    {
        $this->listed = [];
        $this->ofPanel();
        foreach ($this->resources as $resource) {
            if (! $resource instanceof PageResource && $resource->lens() === null) {
                $this->under = [AbilitySubject::Resource, $resource->declaredPath(), $resource->pluralModelLabel()];
                $this->ofResource($resource);
            }
        }
        foreach ($this->resources as $resource) {
            if ($resource instanceof PageResource && $resource->parentResource() === null && ! $resource->isPanelsOwn()) {
                $this->under = [AbilitySubject::Page, $resource->declaredPath(), $resource->page->title()];
                $this->ofPage($resource);
            }
        }

        return $this->listed;
    }

    /** @return array<string, list<string>> The names of every action that the panel declares, by the slug of what declares it. */
    public function actionNames(): array
    {
        $this->actionNames = [];
        $this->all();

        return $this->actionNames;
    }

    private function ofPanel(): void
    {
        $this->add($this->panel->access, []);
        $this->add($this->panel->activityLog?->ability, []);
        $this->add($this->panel->activityLog?->exportAbility, []);
        $user = (string) $this->panel->userModel();
        $this->add($this->panel->accounts->deletionAbility, is_a($user, Model::class, true) ? $user : []);
        /** @var list<NavigationItem|MenuItem|HookComponent> $items */
        $items = [...$this->panel->navigation->items, ...array_merge([], ...$this->panel->navigation->userMenu), ...$this->panel->tenancy->menuItems, ...$this->panel->extensions->hooks];
        foreach ($items as $item) {
            $this->add($item->ability, $item->abilityModel ?? []);
        }
        foreach ($this->resources as $resource) {
            if ($resource instanceof PageResource && $resource->isPanelsOwn()) {
                $this->ofActions($this->actions->all($resource), []);
            }
        }
        $this->ofWidgets(WidgetProps::placed($this->panel->widgets), []);
        $assistant = $this->panel->assistant;
        $this->add($assistant?->ability, []);
        $this->add($this->panel->keepsScreens ? $assistant?->shareAbility : null, []);
        $this->ofWidgets(array_map(fn (OfferedWidget $offered): Placement => $offered->placed, $assistant->widgets ?? []), []);
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function ofResource(Resource $resource): void
    {
        $model = $resource->model();
        $table = $resource->ownTable();
        foreach ([
            'viewAny',
            ...($resource->hasCreatePage() ? ['create'] : []),
            'view', 'update', 'delete',
            ...($resource->hasTrash() ? ['restore', 'forceDelete'] : []),
            ...($table->position === null ? [] : ['reorder']),
            ...($this->panel->savesViews ? ['shareViews'] : []),
        ] as $ability) {
            $this->add($ability, $model);
        }
        // Those that something else decides for a policy without them.
        foreach ([
            ...($resource->resolveExporter() === null ? [] : ['export']),
            ...($resource->resolveImporter() === null ? [] : ['import']),
            ...($this->panel->activityLog !== null && $resource->hasActivityLog() ? ['viewActivity'] : []),
            ...($this->panel->programs->keepAccess() && MemberRecord::isOf($resource, $this->panel) ? [MemberRecord::ABILITY] : []),
            ...($this->panel->collaboration->discussions !== null && $resource->hasDiscussions() ? ['discuss', 'moderateDiscussion'] : []),
        ] as $ability) {
            $this->addOptional($ability, $model);
        }
        foreach ($this->resources as $page) {
            if ($page instanceof PageResource && $page->parentResource() !== null && $page->parentResource()::class === $resource::class) {
                $this->ofPage($page);
            }
        }
        $this->ofParts($resource);
        $this->ofInfolist($resource->resolveInfolist(), $model);
        $this->ofWidgets(WidgetProps::placed([...$resource->headerWidgets(), ...$resource->footerWidgets()]), $model);
        foreach ($this->resources as $lens) {
            if ($lens->lens() !== null && $lens::class === $resource::class) {
                $this->add($lens->lens()->ability, $model);
                $this->ofTable($lens);
            }
        }
        foreach ($this->managers->of($resource) as $registered) {
            $this->ofManager($resource, $registered);
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function ofManager(Resource $resource, RegisteredManager $registered): void
    {
        $related = $registered->manager instanceof NestedManager ? null : array_find($this->resources, fn (Resource $other): bool => $other->model() === $registered->related());
        // A nested resource lists its own.
        if ($related === null) {
            return;
        }
        $managed = $this->managers->bind($resource, $registered, new ($registered->owner), 'update', related: $related);
        $this->ofParts($managed);
        foreach ([...($managed->resolveExporter() === null ? [] : ['export']), ...($managed->resolveImporter() === null ? [] : ['import'])] as $ability) {
            $this->addOptional($ability, $managed->model());
        }
        $joinRow = $registered->manager->joinRowForm();
        if ($joinRow !== null) {
            $this->ofForm($managed, $joinRow, $managed->model());
        }
    }

    private function ofPage(PageResource $resource): void
    {
        $page = $resource->page;
        $model = $resource->abilityModel() ?? [];
        $this->add($page->ability(), $model);
        if ($page instanceof FormPage) {
            $this->add($page->submitAbility(), $model);
        }
        if ($page instanceof Page) {
            $this->add($page->moderateDiscussionAbility(), $model);
            $this->ofWidgets(WidgetProps::placed([...$page->headerWidgets(), ...$page->footerWidgets()]), $model);
        }
        if ($page instanceof Dashboard) {
            $this->ofWidgets(WidgetProps::placed($page->widgets()), $model);
        }
        $this->ofParts($resource);
        $source = $resource->source();
        if ($source !== null) {
            $this->ofTable($source);
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function ofParts(Resource $resource): void
    {
        $subject = self::subject($resource);
        $this->ofActions($this->actions->all($resource), $subject);
        $this->ofForm($resource, $resource->resolveForm(), $subject);
        $this->ofTable($resource);
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function ofTable(Resource $resource): void
    {
        $table = $resource->resolveTable();
        foreach ([...$table->columns, ...$table->filters, ...$table->tabs] as $part) {
            $this->add($part->ability, self::subject($resource));
        }
        foreach ($table->filters as $filter) {
            if ($filter instanceof FormFilter) {
                $this->ofForm($resource, $filter->form(), self::subject($resource));
            }
        }
        if ($resource->lens() !== null) {
            $this->ofActions($this->actions->all($resource), self::subject($resource));
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  class-string<Model>|array{}  $subject
     */
    private function ofForm(Resource $resource, Form $form, string|array $subject): void
    {
        foreach ($form->layouts() as $layout) {
            $this->addAll($layout->shown->allAbilities(), $subject);
            $this->ofActions($this->actions->inLayout($resource, $layout->actions())->all(), $subject);
        }
        foreach ($form->saveButtons as $button) {
            $this->addAll($button->shown->abilities, $subject);
        }
        $this->ofFields($resource, $form->fields, $subject);
        $this->ofEntries($form->entries(), $subject);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $fields
     * @param  class-string<Model>|array{}  $subject
     */
    private function ofFields(Resource $resource, array $fields, string|array $subject): void
    {
        foreach ($fields as $field) {
            $this->addAll([...$field->abilitiesToSee(), ...$field->abilitiesToEdit()], $subject);
            foreach ($field->related?->abilities() ?? [] as [$ability, $model]) {
                $this->add($ability, $model);
            }
            if ($field instanceof TagsInput && $field->newTagsAbility !== null) {
                $this->add($field->newTagsAbility, $field->newTagsModel() ?? []);
            }
            $this->ofActions($this->actions->inLayout($resource, $field->actions())->all(), $subject);
            if ($field instanceof ListField) {
                $holder = $this->holderOf($field) ?? $subject;
                foreach ($field->itemForms() as $form) {
                    $this->ofFields($resource, $form->form->fields, $holder);
                }
            }
        }
    }

    /**
     * The model of a list's own records, whose policy decides on their fields. An item of a JSON column and a row of a join
     * table have none.
     *
     * @return class-string<Model>|null
     */
    private function holderOf(ListField $list): ?string
    {
        $class = $list instanceof RelatedRecord && $list->manager === null || $list instanceof Repeater && ! $list->isJson() && ! $list->isJoinTable
            ? $list->itemForms()[0]->class
            : null;

        return $class !== null && is_a($class, Model::class, true) ? $class : null;
    }

    /** @param class-string<Model>|array{} $subject */
    private function ofInfolist(?Infolist $infolist, string|array $subject): void
    {
        foreach ($infolist?->layouts() ?? [] as $layout) {
            $this->addAll($layout->shown->abilities, $subject);
        }
        $this->ofEntries($infolist->entries ?? [], $subject);
    }

    /**
     * @param  list<Entry>  $entries
     * @param  class-string<Model>|array{}  $subject
     */
    private function ofEntries(array $entries, string|array $subject): void
    {
        foreach ($entries as $entry) {
            $this->addAll($entry->shown->abilities, $subject);
        }
    }

    /**
     * @param  iterable<BoundAction>  $actions
     * @param  class-string<Model>|array{}  $subject
     */
    private function ofActions(iterable $actions, string|array $subject): void
    {
        foreach ($actions as $action) {
            $this->actionNames[$this->under[1] ?? ''][] = $action->name;
            match (true) {
                $action->handler instanceof PageAction => $this->add($action->handler->ability(), $action->handler->abilityModel() ?? []),
                $action->handler !== null => $this->add($action->handler->ability(), $subject),
                $action->definition instanceof UrlAction => $this->add($action->definition->ability, $action->definition->abilityModel ?? $subject),
                $action->isBuiltin('replicate') && is_string($subject) => $this->addOptional('replicate', $subject),
                default => null,
            };
            $this->ofActions($action->footers, $subject);
        }
    }

    /**
     * @param  list<Placement<*>>  $widgets
     * @param  class-string<Model>|array{}  $subject
     */
    private function ofWidgets(array $widgets, string|array $subject): void
    {
        foreach ($widgets as $widget) {
            $this->add($widget->ability, $widget->abilityModel ?? $subject);
        }
    }

    /**
     * @param  array<string>  $abilities
     * @param  class-string<Model>|array{}  $subject
     */
    private function addAll(array $abilities, string|array $subject): void
    {
        foreach ($abilities as $ability) {
            $this->add($ability, $subject);
        }
    }

    /** @param class-string<Model> $model */
    private function addOptional(string $ability, string $model): void
    {
        if ($this->names->isInPolicy($ability, $model)) {
            $this->add($ability, $model);
        }
    }

    /**
     * Each once for what it protects. One that nothing answers is always refused, so it isn't listed.
     *
     * @param  class-string<Model>|array{}  $of
     */
    private function add(?string $ability, string|array $of): void
    {
        $named = $ability === null ? null : $this->names->of($ability, $of);
        if ($ability === null || $named === null) {
            return;
        }
        $listed = new PanelAbility(...$this->under, ability: $named, asked: $ability, of: $of);
        if (! array_any($this->listed, fn (PanelAbility $other): bool => $other->is($listed))) {
            $this->listed[] = $listed;
        }
    }

    /** @return list<string> What keeps a role from holding one check without another. */
    public function problems(): array
    {
        $problems = [];
        $deciders = [];
        foreach ($this->all() as $listed) {
            $name = $listed->ability->name;
            $decider = $this->names->decider(...$listed->question());
            $first = $deciders[$name] ??= $decider;
            if ($first !== $decider) {
                $problems[] = "{$first} and {$decider} are two checks of the panel with one name, [{$name}]. Rename one, so that a role can hold it alone.";
            }
        }

        return array_values(array_unique($problems));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return class-string<Model>|array{}
     */
    private static function subject(Resource $resource): string|array
    {
        $resource = $resource instanceof SourceResource ? $resource->page : $resource;

        return $resource instanceof PageResource ? $resource->abilityModel() ?? [] : $resource->model();
    }
}
