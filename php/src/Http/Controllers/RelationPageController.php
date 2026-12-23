<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\ActionSchema;
use Halogen\Http\FormChoices;
use Halogen\Http\ListTables;
use Halogen\Http\PanelNavigation;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordValues;
use Halogen\Http\Reload;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceSchema;
use Halogen\Http\SubNavigation;
use Halogen\Icons\IconDrawings;
use Halogen\PanelResources;
use Halogen\Relations\ManagerTables;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Breadcrumb;
use Halogen\Schema\PageComponent;
use Halogen\Schema\ResourceRecord;
use Halogen\Support\RecordKey;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\OnceProp;
use Inertia\Response;

/**
 * A record's page of its related records, for whoever may view the record.
 *
 * @internal
 */
final readonly class RelationPageController
{
    public function __construct(
        private PanelResources $resources,
        private RelationManagers $managers,
        private ManagerTables $managerTables,
        private ResourceAccess $access,
        private RecordForm $form,
        private RecordValues $values,
        private ResourceSchema $schema,
        private ActionSchema $actionSchema,
        private ListTables $tables,
        private FormChoices $choices,
        private SubNavigation $subNavigation,
        private PanelNavigation $navigation,
    ) {}

    public function __invoke(Request $request, #[RouteParameter('resource')] string $resource, #[RouteParameter('record')] string $record, #[RouteParameter('relation')] string $relation): Response
    {
        $holder = $this->resources->get($resource);
        $registered = array_find($this->managers->pages($holder), fn (RegisteredManager $one): bool => $one->name === $relation) ?? abort(404);
        $owner = RecordQuery::ofRoute($holder, $record)->firstOrFail();
        $this->access->authorize($holder, 'view', $owner);
        $related = $this->resources->ofModel($registered->related()) ?? abort(404);
        $this->access->authorize($related, 'viewAny');
        $managed = $this->managerTables->shown($holder, $registered, $owner) ?? abort(404);
        if (Reload::isOfShared($request, PageComponent::ResourcesRelated->value)) {
            return Inertia::render(PageComponent::ResourcesRelated->value);
        }
        $title = $registered->manager->shownTitle($registered->owner);
        $tabs = $this->subNavigation->props($holder, $owner, $registered->manager::class);
        $icons = IconDrawings::in($tabs['subNavigation'], $registered->manager->icon());

        return Inertia::render(PageComponent::ResourcesRelated->value, [
            'title' => $title,
            'record' => $this->record($holder, $owner),
            'relation' => $registered->tab(),
            'breadcrumbs' => $this->breadcrumbs($holder, $owner, $title),
            ...$tabs,
            'resource' => $this->resource($holder, $owner),
            ...($icons === null ? [] : ['iconNodes' => $icons]),
            $registered->prop() => fn (): array => $this->managerTables->table($request, $managed),
        ]);
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function record(Resource $resource, Model $owner): ResourceRecord
    {
        $title = $resource->resolveRecordTitle()?->name();

        return new ResourceRecord([$owner->getRouteKeyName() => $this->key($owner), ...($title === null ? [] : [$title => $this->title($resource, $owner)])]);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<Breadcrumb>
     */
    private function breadcrumbs(Resource $resource, Model $owner, string $title): array
    {
        return [
            ...$this->navigation->breadcrumbs($resource),
            new Breadcrumb($resource->navigationLabel(), $this->resources->url($resource, 'index')),
            new Breadcrumb($this->title($resource, $owner), $resource->hasViewPage() ? $this->resources->url($resource, 'show', $owner) : Absent::Property),
            new Breadcrumb($title),
        ];
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function title(Resource $resource, Model $owner): string
    {
        return $this->values->title($resource, $owner) ?? $this->key($owner);
    }

    private function key(Model $owner): string
    {
        return (string) RecordKey::of($owner->getRouteKey());
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function resource(Resource $resource, Model $owner): OnceProp
    {
        $schema = $this->schema->of($resource, $this->actionSchema->form($resource, $this->form->fields($resource, $owner), $owner), $this->tables->of($resource), $this->choices->grant(), breadcrumbs: $this->navigation->breadcrumbs($resource));

        return Inertia::once(fn () => $schema)->as("resource:{$schema->slug}:".hash('xxh128', json_encode($schema, JSON_THROW_ON_ERROR)));
    }
}
