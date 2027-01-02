<?php

declare(strict_types=1);

namespace Halogen\Relations;

use Closure;
use Halogen\Action\Page;
use Halogen\Http\ActionSchema;
use Halogen\Http\ActionStates;
use Halogen\Http\FormChoices;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTables;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordList;
use Halogen\Http\RecordValues;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\ResourceSchema;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Map;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\Operation;
use Halogen\Schema\RelationManagerTab;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Inertia\Inertia;

/**
 * The related records that a record's pages show.
 *
 * @internal
 */
final readonly class ManagerTables
{
    public function __construct(
        private RelationManagers $managers,
        private PanelResources $resources,
        private ResourceAccess $access,
        private ResourceActions $actions,
        private ActionStates $states,
        private RecordForm $form,
        private RecordValues $values,
        private ResourceSchema $schema,
        private ActionSchema $actionSchema,
        private ListTables $tables,
        private FormChoices $choices,
    ) {}

    /**
     * The tabs of a record's View or edit page, whose tables load as each opens.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, mixed>
     */
    public function props(Request $request, Resource $resource, Model $owner, Page $page): array
    {
        $open = $request->query('relation');
        $tabs = $props = $badges = [];
        foreach ($this->managers->tabs($resource) as $registered) {
            $managed = $registered->isShownOn($page) ? $this->shown($resource, $registered, $owner, $page) : null;
            if ($managed === null) {
                continue;
            }
            $group = $registered->group === null ? null : Str::slug($registered->group->label);
            $tabs[$group === null ? "tab:{$registered->name}" : "group:{$group}"][] = $registered;
            $table = fn (): array => $this->table($request, $managed);
            $isOpen = $registered->manager->isEager() || is_string($open) && in_array($open, [$registered->name, $group], true);
            $props[$registered->prop()] = $isOpen ? $table : Inertia::optional($table);
            $badges[$registered->name] = $registered;
        }

        return [
            'relationManagers' => array_values(array_map($this->tab(...), $tabs)),
            ...($tabs !== [] && $resource->hasCombinedRelationManagers() ? ['relationManagersCombined' => true] : []),
            ...($this->badged($badges) ? ['relationManagerBadges' => Inertia::defer($this->badges($badges, $owner))] : []),
            ...$props,
        ];
    }

    /**
     * The manager on the record, where the user lists what it relates and the host shows it there.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function shown(Resource $resource, RegisteredManager $registered, Model $owner, ?Page $page = null): ?ManagedResource
    {
        $related = $this->resources->ofModel($registered->related());
        if ($related === null || ! $this->access->shares($related) || ! $registered->manager->isVisible($owner)) {
            return null;
        }

        return $this->managers->bind($resource, $registered, $owner, $registered->isPage || $page === Page::View ? 'view' : 'update', isReadOnly: $page === Page::View && $registered->manager->isReadOnly(), related: $related);
    }

    /** @return array<string, mixed> */
    public function table(Request $request, ManagedResource $resource): array
    {
        $table = $this->tables->of($resource);
        $fields = $this->form->fields($resource, null);
        $list = new RecordList($resource, $table, ListQuery::read($request, $table, $resource->registered->name), $this->access, $this->values, $this->states,
            $this->actions->ofRows($resource), $this->actions->ofToolbar($resource), namespace: $resource->registered->name);
        $icons = $list->iconNodes();
        $versions = $list->versions();
        $header = $this->states->of($resource->holder, $this->actions->ofOwner($resource)->all(), $resource->owner);
        $indicators = $list->filterIndicators();
        // A record of a manager has no page, so that only the table's own URLs lead its rows away.
        $urls = $table->declared->recordUrl === null ? null : $list->urls();

        return [
            'resource' => $this->schema->of($resource, $this->actionSchema->form($resource, $fields, null), $table, $this->choices->grant(), owner: $header),
            ...($header->entries === [] ? [] : ['headerActionStates' => $header]),
            'optionLabels' => $resource->isReadOnly ? new Map : $this->form->optionLabels($fields, null, Operation::Create),
            'records' => $list->records(),
            ...(($groups = $list->groups()) === null ? [] : ['groups' => $groups]),
            ...(($summaries = $list->tableSummaries()) === null ? [] : ['summaries' => $summaries]),
            ...(($forms = $list->filterForms()) === null ? [] : ['filterForms' => $forms]),
            ...($indicators === null || $indicators->entries === [] ? [] : ['filterIndicators' => $indicators]),
            'query' => $list->query(),
            'can' => $list->can(),
            'recordActions' => $list->actions(),
            'bulkActions' => $list->bulkActions(),
            ...($icons->entries === [] ? [] : ['recordIconNodes' => $icons]),
            ...($urls === null || $urls->entries === [] ? [] : ['recordUrls' => $urls]),
            ...($versions === null || $versions->entries === [] ? [] : ['recordVersions' => $versions]),
        ];
    }

    /** @param non-empty-list<RegisteredManager> $managers Those of one tab. */
    private function tab(array $managers): RelationManagerTab
    {
        $group = $managers[0]->group;

        return $group === null ? $managers[0]->tab() : new RelationManagerTab(
            $group->label,
            Str::slug($group->label),
            icon: $group->icon ?? Absent::Property,
            managers: array_map(fn (RegisteredManager $one): RelationManagerTab => $one->tab(), $managers),
        );
    }

    /** @param array<RegisteredManager> $managers */
    private function badged(array $managers): bool
    {
        return array_any($managers, fn (RegisteredManager $one): bool => $one->overrides('badge'));
    }

    /**
     * @param  array<string, RegisteredManager>  $managers
     * @return Closure(): Map<NavigationBadge>
     */
    private function badges(array $managers, Model $owner): Closure
    {
        return fn (): Map => new Map(array_filter(array_map(fn (RegisteredManager $one) => rescue(fn () => $one->manager->badge($owner)), $managers)));
    }
}
