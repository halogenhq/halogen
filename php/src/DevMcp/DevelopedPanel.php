<?php

declare(strict_types=1);

namespace Halogen\DevMcp;

use Composer\InstalledVersions;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\Page;
use Halogen\Ai\AiAccess;
use Halogen\Ai\ProgramOperation;
use Halogen\Ai\Server;
use Halogen\Ai\Tools\FieldSchemas;
use Halogen\Http\ActionSchema;
use Halogen\Http\FormChoices;
use Halogen\Http\ListTables;
use Halogen\Http\PanelNavigation;
use Halogen\Http\RecordForm;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\ResourceSchema;
use Halogen\Http\ViewedRecord;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Plugin;
use Halogen\Records\Exposed;
use Halogen\Records\JsonSchemas;
use Halogen\Records\ProgramActions;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Schema\EntryAction;
use Halogen\Schema\EntryStates;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\Resource as Schema;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Widgets\Placement;
use Halogen\Widgets\WidgetProps;
use Illuminate\Database\Eloquent\Model;
use ReflectionClass;
use stdClass;

/**
 * The panel that serves the call, as its code declares it or as one of its users gets it.
 *
 * @internal
 */
final readonly class DevelopedPanel
{
    private const array PAGES = ['index' => Page::Index, 'create' => Page::Create, 'edit' => Page::Edit, 'view' => Page::View];

    public function __construct(
        private PanelDefinition $panel,
        private PanelResources $resources,
        private RelationManagers $managers,
        private ResourceAccess $access,
        private ResourceSchema $schema,
        private ResourceActions $actions,
        private ActionSchema $actionSchema,
        private RecordForm $form,
        private ListTables $tables,
        private FormChoices $choices,
        private PanelNavigation $navigation,
        private PolicyMethods $methods,
        private CurrentTenant $tenant,
        private ProgramActions $programs,
        private FieldSchemas $schemas,
    ) {}

    /** @return array<string, mixed> */
    public function summary(): array
    {
        return [
            'id' => $this->panel->id,
            'path' => '/'.trim($this->panel->path, '/'),
            ...($this->panel->renderer === null ? [] : ['renderer' => $this->panel->renderer->id]),
            'tenancy' => $this->panel->tenant !== null,
            'plugins' => array_map(fn (Plugin $plugin): array => ['id' => $plugin->id(), 'name' => class_basename($plugin), 'version' => self::version($plugin)], array_values($this->panel->plugins->all)),
            'resources' => array_map($this->resourceSummary(...), array_values($this->resources->all())),
        ];
    }

    /** @return \Halogen\Resource<Model> */
    public function resource(string $slug): Resource
    {
        $named = array_filter($this->resources->all(), fn (Resource $resource): bool => $resource->slug() === $slug);

        return array_find($named, fn (Resource $resource): bool => $resource->parentResource() === null) ?? array_first($named)
            ?? throw new Refusal("The panel `{$this->panel->id}` has no resource `{$slug}`. Find one with `list-resources`.");
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @return list<key-of<self::PAGES>>
     */
    public function pages(Resource $resource): array
    {
        if (! $resource->hasPages()) {
            return [];
        }

        return array_keys(array_filter([
            'index' => true,
            'create' => ! $resource->isSimple() && $resource->hasCreatePage(),
            'edit' => ! $resource->isSimple(),
            'view' => true,
        ]));
    }

    /** @return array<string, mixed> */
    public function describe(string $slug): array
    {
        $resource = $this->resource($slug);
        $widget = fn (Placement $placed, string $place): array => ['name' => $placed->widget()->name(), 'component' => $placed->widget()->component(), 'place' => $place];

        return $this->shown([
            'panel' => $this->panel->id,
            'resource' => $this->resourceSummary($resource),
            'schema' => $this->schemaOf($resource, isViewed: true),
            'headerActions' => array_map(fn (Page $page): array => $this->actionSchema->of($resource, $this->actions->ofHeader($resource, $page)), self::PAGES),
            'widgets' => [
                ...array_map(fn (Placement $placed): array => $widget($placed, 'header'), WidgetProps::placed($resource->headerWidgets())),
                ...array_map(fn (Placement $placed): array => $widget($placed, 'footer'), WidgetProps::placed($resource->footerWidgets())),
            ],
            'abilities' => $this->methods->ofComponents($resource),
            'jsonSchemas' => $this->jsonSchemas($resource),
        ]);
    }

    /**
     * @param  key-of<self::PAGES>  $page
     * @return array<string, mixed>
     */
    public function pageSchema(string $slug, string $page, string $key): array
    {
        $resource = $this->resource($slug);
        $ability = ['index' => 'viewAny', 'create' => 'create'][$page] ?? null;
        if ($ability !== null && ! $this->access->allows($resource, $ability)) {
            throw new Refusal("The resource's policy doesn't let the user `{$key}` open its `{$page}` page.");
        }
        $header = $this->actions->ofHeader($resource, self::PAGES[$page]);
        $shown = $this->shown([
            'panel' => $this->panel->id,
            'resource' => $slug,
            'page' => $page,
            'schema' => $this->schemaOf($resource, isViewed: $page === 'view'),
            'headerActions' => $this->actionSchema->of($resource, $header),
        ]);
        if ($ability !== null) {
            /** @var list<stdClass> $drawn */
            $drawn = $shown['headerActions'];
            $shown['headerActions'] = self::offered($drawn, $this->offeredNames($resource, $header));
        }

        return $shown;
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function schemaOf(Resource $resource, bool $isViewed): Schema
    {
        $infolist = $isViewed ? $resource->resolveInfolist() : null;
        $shown = $this->access->infolist($resource, null, fn (array $items): array => array_map(
            fn (BoundAction $action): EntryAction => new EntryAction($this->actionSchema->one($resource, $action)),
            array_values(array_filter(array_map(fn (mixed $item): ?BoundAction => $this->actions->placed($resource, $item), $items))),
        ));

        return $this->schema->of(
            $resource,
            $this->actionSchema->form($resource, $this->form->fields($resource, null), null),
            $this->tables->of($resource),
            $this->choices->grant(),
            $infolist === null ? null : new ViewedRecord($infolist->toSchema($shown), new EntryStates(new Map([]), new Map([]))),
            // A cluster's URL names a tenant, which no declaration has.
            $this->panel->tenant === null || $this->tenant->get() !== null ? $this->navigation->breadcrumbs($resource) : [],
        );
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, mixed>
     */
    private function resourceSummary(Resource $resource): array
    {
        $parent = $resource->parentResource();

        return [
            'slug' => $resource->slug(),
            'model' => class_basename($resource->model()),
            'label' => $resource->navigationLabel(),
            'pages' => $this->pages($resource),
            ...($parent === null ? [] : ['parent' => $parent->slug()]),
            'relationManagers' => array_map(fn (RegisteredManager $manager): array => ['name' => $manager->name, 'label' => $manager->tab()->label], $this->managers->of($resource)),
            'policy' => $this->methods->ofResource($resource),
            ...array_filter(['aiAccess' => $this->accessOf($resource, Server::Mcp), 'apiAccess' => $this->accessOf($resource, Server::Api)]),
        ];
    }

    /**
     * What the resource opens to the server's programs, or null for nothing.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, list<string>>|null
     */
    private function accessOf(Resource $resource, Server $server): ?array
    {
        $access = $server->access($resource);
        if (! $access->isOpen()) {
            return null;
        }
        $operations = ['read' => ProgramOperation::ViewAny, 'create' => ProgramOperation::Create, 'update' => ProgramOperation::Update, 'delete' => ProgramOperation::Delete];
        $actions = $this->programs->opened(new Exposed($resource, $access));
        $named = fn (bool $isBulk): array => array_keys(array_filter($actions, fn (BoundAction $action): bool => ($action->kind === ActionKind::Bulk) === $isBulk));

        return [
            'operations' => array_keys(array_filter($operations, $access->opens(...))),
            'actions' => $named(false),
            'bulkActions' => $named(true),
            'relationManagers' => array_values(array_map(fn (RegisteredManager $manager): string => $manager->name, array_filter($this->managers->of($resource), fn (RegisteredManager $manager): bool => in_array($manager->manager::class, $access->relationManagers, true)))),
            'excludedFields' => $access->withheld,
        ];
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, mixed>
     */
    private function jsonSchemas(Resource $resource): array
    {
        $at = new Exposed($resource, AiAccess::none());
        $inputs = ['actions' => [], 'bulkActions' => []];
        foreach ($this->actions->all($resource) as $action) {
            if ($action->fields !== []) {
                $inputs[$action->kind === ActionKind::Bulk ? 'bulkActions' : 'actions'][$action->name] ??= JsonSchemas::ofFields($action->fields);
            }
        }

        return [
            'create' => JsonSchemas::input($at, Operation::Create),
            'update' => JsonSchemas::input($at, Operation::Edit),
            'filters' => $this->schemas->filters($this->tables->of($resource)),
            ...array_map(fn (array $schemas): object => (object) $schemas, $inputs),
        ];
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<string>
     */
    private function offeredNames(Resource $resource, BoundActions $header): array
    {
        $offered = array_filter($header->all(), fn (BoundAction $action): bool => $action->isVisible(null) && $this->access->answers($resource, $action, null)->allowed());

        return array_values(array_map(fn (BoundAction $action): string => $action->name, $offered));
    }

    /**
     * @param  list<stdClass>  $drawn
     * @param  list<string>  $names
     * @return list<stdClass>
     */
    private static function offered(array $drawn, array $names): array
    {
        $kept = [];
        foreach ($drawn as $item) {
            if (! isset($item->group)) {
                if (in_array($item->name ?? null, $names, true)) {
                    $kept[] = $item;
                }

                continue;
            }
            /** @var list<stdClass> $within */
            $within = $item->group;
            $item->group = self::offered($within, $names);
            if ($item->group !== []) {
                $kept[] = $item;
            }
        }

        return $kept;
    }

    /**
     * @param  array<string, mixed>  $answer
     * @return array<string, mixed>
     */
    private function shown(array $answer): array
    {
        $written = json_decode(json_encode($answer, JSON_THROW_ON_ERROR), flags: JSON_THROW_ON_ERROR);

        /** @var array<string, mixed> */
        return (array) (new Redaction(rtrim(config()->string('app.url'), '/')))->of($written);
    }

    /** The version of the Composer package that holds the plugin, or null for the application's own. */
    private static function version(Plugin $plugin): ?string
    {
        $file = (string) (new ReflectionClass($plugin))->getFileName();
        $root = InstalledVersions::getRootPackage()['name'];
        foreach (InstalledVersions::getInstalledPackages() as $package) {
            $path = $package === $root ? null : InstalledVersions::getInstallPath($package);
            if ($path !== null && str_starts_with($file, realpath($path).DIRECTORY_SEPARATOR)) {
                return InstalledVersions::getPrettyVersion($package);
            }
        }

        return null;
    }
}
