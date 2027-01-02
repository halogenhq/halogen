<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Action;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\Item;
use Halogen\Action\Page;
use Halogen\Action\ResourceAction;
use Halogen\Action\ViewAction;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Attributes\ClassAttributes;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Entries\Infolist;
use Halogen\Export\Exporter;
use Halogen\Form\Form;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Http\PageResource;
use Halogen\Http\ResourceActions;
use Halogen\I18n\Words;
use Halogen\Imports\Importer;
use Halogen\Navigation\JoinsCluster;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Relations\ManagedResource;
use Halogen\Schema\PageHeading;
use Halogen\Schema\Width;
use Halogen\Stores\DeletesRecords;
use Halogen\Stores\RecordStore;
use Halogen\Stores\StoreConnection;
use Halogen\Stores\StoreQuery;
use Halogen\Support\Name;
use Halogen\Table\Computed;
use Halogen\Table\Lens;
use Halogen\Table\Table;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\TenantOwnership;
use Halogen\Widgets\NoFilters;
use Halogen\Widgets\Placement;
use Halogen\Widgets\RelatedTrend;
use Halogen\Widgets\Widget;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\SoftDeletingScope;
use Illuminate\Support\Str;
use LogicException;
use ReflectionMethod;

/**
 * @template TModel of Model
 */
abstract class Resource
{
    /** @use HasWriteHooks<TModel> */
    use HasWriteHooks;

    use JoinsCluster;

    /** @var class-string<TModel> Without one, `PostResource` manages the application's `Models\Post`. */
    protected string $model;

    /**
     * What keeps the records, in place of the model's table. The model then says their key and casts.
     *
     * @var class-string<RecordStore<TModel>>|null
     */
    protected ?string $recordStore = null;

    /** @var self<Model>|null What the resource is nested in, in the panel that has both. */
    private ?self $parentResource = null;

    private ?Model $parentRecord = null;

    private ?Lens $lens = null;

    /** @var list<ResourcesUsing> */
    private array $additions = [];

    private bool $isOfPlugin = false;

    /** @var list<string> */
    private array $withheld = [];

    /** @param Columns<TModel> $columns */
    abstract public function form(Columns $columns): Form;

    /** @param Columns<TModel> $columns */
    abstract public function table(Columns $columns): Table;

    /**
     * What the user downloads of the list. `Exporter::make()` holds the list's own columns.
     *
     * @param  Columns<TModel>  $columns
     */
    public function export(Columns $columns): ?Exporter
    {
        return null;
    }

    /**
     * What a file of the user's writes.
     *
     * @param  Columns<TModel>  $columns
     */
    public function import(Columns $columns): ?Importer
    {
        return null;
    }

    /**
     * How the command palette finds a record. Null leaves the resource out of it.
     *
     * @param  Columns<TModel>  $columns
     */
    public function globalSearch(Columns $columns): ?GlobalSearch
    {
        return null;
    }

    /**
     * What the View page shows of a record, in place of its form.
     *
     * @param  Columns<TModel>  $columns
     */
    public function infolist(Columns $columns): ?Infolist
    {
        return null;
    }

    /** The resource's place in the panel's URLs. */
    public function slug(): string
    {
        return ClassAttributes::of($this, Slug::class)->slug ?? $this->name()->slug();
    }

    public function modelLabel(): string
    {
        return Words::text($this->name()->modelLabel());
    }

    /** Follows `modelLabel()`. */
    public function pluralModelLabel(): string
    {
        return $this->declares('modelLabel') ? Words::plural($this->modelLabel()) : Words::text($this->name()->pluralModelLabel());
    }

    /** Follows `pluralModelLabel()`. */
    public function navigationLabel(): string
    {
        return $this->declares('modelLabel') || $this->declares('pluralModelLabel')
            ? Words::title($this->pluralModelLabel())
            : Words::text($this->name()->navigationLabel());
    }

    /**
     * The column that a record goes by, in its page's title and in the toast of its save.
     *
     * @param  Columns<TModel>  $columns
     * @return Column<TModel, mixed>|null
     */
    public function recordTitle(Columns $columns): ?Column
    {
        return null;
    }

    /**
     * What a record goes by where one column doesn't say it, or null for `recordTitle()`. A list asks for it on each row, so
     * load what it reads in `query()`.
     *
     * @param  TModel  $record
     */
    public function recordTitleUsing(Model $record): ?string
    {
        return null;
    }

    /**
     * The integer column that counts the record's saves. A save from an older count writes nothing, and the form merges the
     * other save's values. Without one, the version is a hash of the form's columns and of `updated_at`.
     *
     * @param  Columns<TModel>  $columns
     * @return Column<TModel, int>|null
     */
    public function version(Columns $columns): ?Column
    {
        return null;
    }

    /**
     * Why the record can't change, or null where it can. The Edit page shows its form read-only under the reason, and a
     * save answers 409 with it. A save asks again on the locked row.
     *
     * @param  TModel  $record
     */
    public function formLocked(Model $record): ?string
    {
        return null;
    }

    /** Whether the panel's activity log keeps the records' writes, which the View page shows. */
    public function hasActivityLog(): bool
    {
        return true;
    }

    /**
     * Whether a user who reads a record's timeline, and may update the record, can put back the earlier values of a change.
     * The restore goes through the form, as a save does.
     */
    public function isRestorable(): bool
    {
        return false;
    }

    /** Whether the list creates and edits the records in a modal. Their View page stays, where the policy has `view()`. */
    public function isSimple(): bool
    {
        return false;
    }

    /** Whether each record has a discussion on its View and edit pages, which the panel's `discussions()` keeps. */
    public function hasDiscussions(): bool
    {
        return false;
    }

    /** Whether the panel creates records here. A second resource of a model may leave it to the first. */
    public function hasCreatePage(): bool
    {
        return true;
    }

    /** Whether a page of the panel changes a record. Without it, a row of the list opens the View page, and an editable column still saves. */
    public function hasEditPage(): bool
    {
        return true;
    }

    /**
     * What the list, or the create page, shows above its content in place of its defaults: each part that you set. A lens
     * keeps a heading of its own.
     */
    public function pageHeading(Page $page): ?PageHeading
    {
        return null;
    }

    /**
     * The same of a record's View or edit page.
     *
     * @param  TModel  $record
     */
    public function recordHeading(Page $page, Model $record): ?PageHeading
    {
        return null;
    }

    /** Whether a save from an older version of the record is refused. Without it, the last save wins. */
    public function hasVersionCheck(): bool
    {
        return true;
    }

    /** Whether each record has a View page. Without it, the policy's `view()` still decides who gets a record's private files and its other pages. */
    public function hasViewPage(): bool
    {
        return true;
    }

    /**
     * What holds each record's tenant, in a panel with tenants: a BelongsTo relation to the tenant, or to a record that a
     * tenant owns, or a BelongsToMany relation to the tenants. The panel writes it, so the form has no field of it.
     *
     * @param  Columns<TModel>  $columns
     * @return Relation<BelongsTo<*, *>|BelongsToMany<*, *, *, *>>|null
     */
    public function tenantOwnershipRelationship(Columns $columns): ?Relation
    {
        return null;
    }

    /** False shares the records between the tenants of a panel. */
    public function isScopedToTenant(): bool
    {
        return true;
    }

    /**
     * Whether a tenant has to pay for the resource's pages, in a panel with a billing provider. As the panel's
     * `requiresTenantSubscription()` says, unless it returns true or false.
     */
    public function requiresTenantSubscription(): ?bool
    {
        return null;
    }

    /**
     * Nests the resource under the records of another: the BelongsTo relation to the record whose pages its own go under, as
     * in `/meetups/6/agenda-items/19`. The panel opens them to whoever may view that record, keeps every read and write to
     * what belongs to it, and writes the relation itself, so the form has no field of it.
     *
     * @param  Columns<TModel>  $columns
     * @return Relation<BelongsTo<*, *>>|null
     */
    public function parentRelationship(Columns $columns): ?Relation
    {
        return null;
    }

    /**
     * The actions in the list's header, which run on no record.
     *
     * @return list<Item|class-string<ResourceAction<*, *>>>
     */
    public function indexHeaderActions(): array
    {
        return [];
    }

    /** @return list<Item|class-string<ResourceAction<*, *>>> */
    public function createHeaderActions(): array
    {
        return [];
    }

    /**
     * The pages of a record that its other pages lead to as tabs, in order.
     *
     * @return list<SubNavigationPage>
     */
    public function recordSubNavigation(): array
    {
        return [];
    }

    /**
     * The related records that a record's View and edit pages show, each manager or group of them in a tab.
     *
     * @return list<class-string<RelationManager<*, *>>|ResourceRelationManager|RelationGroup>
     */
    public function relationManagers(): array
    {
        return [];
    }

    /** Whether the form is the first of the relation managers' tabs, rather than over them. */
    public function hasCombinedRelationManagers(): bool
    {
        return false;
    }

    /**
     * The widgets over the resource's list and its record's pages. `on()` keeps one to some of them.
     *
     * @return list<class-string<Widget<NoFilters>>|Placement<NoFilters>>
     */
    public function headerWidgets(): array
    {
        return [];
    }

    /** @return list<class-string<Widget<NoFilters>>|Placement<NoFilters>> */
    public function footerWidgets(): array
    {
        return [];
    }

    /**
     * Edit, where the resource has that page and no tab of the record leads to it.
     *
     * @param  Columns<TModel>  $columns
     * @return list<Item|class-string<Action<*, *>|ResourceAction<*, *>>>
     */
    public function viewHeaderActions(Columns $columns): array
    {
        return $this->hasEditPage() && ! $this->hasTab(Page::Edit) ? [EditAction::make()] : [];
    }

    /**
     * Delete, after View where the resource has that page and no tab of the record leads to it.
     *
     * @param  Columns<TModel>  $columns
     * @return list<Item|class-string<Action<*, *>|ResourceAction<*, *>>>
     */
    public function editHeaderActions(Columns $columns): array
    {
        return [...($this->hasViewPage() && ! $this->hasTab(Page::View) ? [ViewAction::make()] : []), ...($this->deletes() ? [DeleteAction::make()] : [])];
    }

    /**
     * Runs before a record leaves the trash. An exception leaves it there.
     *
     * @param  TModel  $record
     */
    public function beforeRestore(Model $record): void {}

    /** @param TModel $record */
    public function afterRestore(Model $record): void {}

    /**
     * Runs before a record of the trash is deleted for good. `beforeDelete()` ran as it went there.
     *
     * @param  TModel  $record
     */
    public function beforeForceDelete(Model $record): void {}

    /** @param TModel $record */
    public function afterForceDelete(Model $record): void {}

    /** @param list<TModel> $records Every record of the list, or of a tree those under the one parent, in their new order. The positions aren't written yet. */
    public function beforeReorder(array $records): void {}

    /** @param list<TModel> $records */
    public function afterReorder(array $records): void {}

    /**
     * The records that the user reaches. The list, each page of a record and each write start from it.
     *
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public function query(Builder $query): Builder
    {
        return $query;
    }

    /**
     * The list's URL in the panel of the request, under its tenant.
     *
     * @param  array<string, mixed>  $query
     * @param  Model|null  $parent  The record whose pages a nested resource's go under.
     * @param  string|null  $panel  The ID of another panel that has the resource.
     */
    final public static function indexUrl(array $query = [], ?Model $parent = null, ?string $panel = null): string
    {
        return self::pageUrl('index', query: $query, parent: $parent, panel: $panel);
    }

    /** @param array<string, mixed> $query What the form starts with goes in `fill`, as in `['fill' => ['post_id' => $post->id]]`. */
    final public static function createUrl(array $query = [], ?Model $parent = null, ?string $panel = null): string
    {
        return self::pageUrl('create', query: $query, parent: $parent, panel: $panel);
    }

    final public static function viewUrl(Model $record, ?string $panel = null): string
    {
        return self::pageUrl('show', $record, panel: $panel);
    }

    final public static function editUrl(Model $record, ?string $panel = null): string
    {
        return self::pageUrl('edit', $record, panel: $panel);
    }

    /** @param array<string, mixed> $query */
    private static function pageUrl(string $verb, ?Model $record = null, array $query = [], ?Model $parent = null, ?string $panel = null): string
    {
        $resources = PanelResources::of($panel);
        $resource = $resources->get(static::class);

        return $resources->url($parent === null ? $resource : $resource->under($parent), $verb, $record, $query, isAbsolute: true);
    }

    /** The record of the URL that a nested resource's records belong to. */
    final public function parentRecord(): ?Model
    {
        return $this->parentRecord;
    }

    /**
     * @internal
     *
     * @param  self<Model>  $parent
     */
    final public function nestIn(self $parent): void
    {
        $this->parentResource = $parent;
    }

    /**
     * @internal
     *
     * @return self<Model>|null
     */
    final public function parentResource(): ?self
    {
        return $this->parentResource;
    }

    /**
     * The resource with the records of one parent record alone. The caller has asked whether the user may view it.
     *
     * @internal
     */
    final public function under(Model $parent): static
    {
        if ($this->parentResource === null || ! is_a($parent, $this->parentResource->model())) {
            throw new LogicException(static::class.' is under no '.$parent::class.'. Name the relation to it with `parentRelationship()`.');
        }
        $bound = clone $this;
        $bound->parentRecord = $parent;
        $bound->bound($parent);

        return $bound;
    }

    /** @internal */
    protected function bound(Model $parent): void {}

    /**
     * The same under what its parent's own URL found, for a page of a nested resource's record.
     *
     * @internal
     *
     * @param  self<Model>  $parent
     */
    final public function inside(self $parent): static
    {
        $placed = clone $this;
        $placed->parentResource = $parent;

        return $placed;
    }

    /**
     * The resource under the parent of its record. Null where a nested resource's record has none, or one in the trash.
     *
     * @internal
     *
     * @param  TModel  $record
     */
    final public function around(Model $record): ?static
    {
        if ($this->isPlaced()) {
            return $this;
        }
        $parent = $this->parentOf($record);

        return $parent === null ? null : $this->under($parent);
    }

    /**
     * Whether its pages have URLs without a record of its own: a nested resource's need their parent.
     *
     * @internal
     */
    final public function isPlaced(): bool
    {
        return $this->hasPages() && ($this->parentResource === null || $this->parentRecord !== null);
    }

    /**
     * Whether the host wrote a `saveRecord()` of its own, here or on the relation manager.
     *
     * @internal
     */
    final public function replacesSave(): bool
    {
        $host = $this instanceof ManagedResource ? $this->host : $this;

        return ! in_array((new ReflectionMethod($host, 'saveRecord'))->getDeclaringClass()->getName(), [self::class, RelationManager::class], true);
    }

    /**
     * The parent of a nested resource's record.
     *
     * @internal
     *
     * @param  TModel  $record
     */
    final public function parentOf(Model $record): ?Model
    {
        $relation = $this->resolveParentRelationship()?->name();
        if ($relation === null || $this->parentRecord !== null) {
            return $this->parentRecord;
        }
        if (! $record->relationLoaded($relation)) {
            $link = $record->{$relation}();
            assert($link instanceof BelongsTo);
            $record->setRelation($relation, $link->getResults());
        }
        $parent = $record->getRelation($relation);

        return $parent instanceof Model ? $parent : null;
    }

    /**
     * The column that holds the parent's key, with the key of the one in the URL.
     *
     * @internal
     *
     * @return array<string, mixed>
     */
    final public function parentKey(): array
    {
        $relation = $this->parentLink();

        return $relation === null || $this->parentRecord === null ? [] : [$relation->getForeignKeyName() => $this->parentRecord->getAttribute($relation->getOwnerKeyName())];
    }

    /**
     * @internal
     *
     * @return BelongsTo<Model, Model>|null
     */
    final public function parentLink(): ?BelongsTo
    {
        $name = $this->resolveParentRelationship()?->name();

        /** @var BelongsTo<Model, Model>|null */
        return $name === null ? null : (new ($this->model()))->{$name}();
    }

    /**
     * Its place in the panel's URLs, with the parent's key where the resource is under one.
     *
     * @internal
     */
    final public function path(): string
    {
        if ($this instanceof ManagedResource) {
            return $this->related->path();
        }
        if ($this->parentRecord === null) {
            return $this instanceof PageResource ? $this->addressed() : $this->declaredPath();
        }
        $key = $this->parentRecord->getRouteKey();

        return "{$this->parentResource?->path()}/".rawurlencode(is_scalar($key) ? (string) $key : '')."/{$this->slug()}";
    }

    /**
     * The same for every parent.
     *
     * @internal
     */
    final public function declaredPath(): string
    {
        if ($this instanceof ManagedResource) {
            return $this->related->declaredPath();
        }

        return $this->parentResource === null ? $this->clusteredPath() : "{$this->parentResource->declaredPath()}/{$this->slug()}";
    }

    /**
     * What the resource opens to AI, the panel's assistant and the clients of its MCP server, which is nothing unless it says
     * so. A call runs as its user, under the policy, the tenant and the form's rules. A plugin's resource opens nothing until
     * the application opens it with `ResourceAdditions::openToAi()`, which opens the reads of a resource that says nothing.
     *
     * @param  Columns<TModel>  $columns
     */
    public function ai(Columns $columns): AiAccess
    {
        return AiAccess::undeclared();
    }

    /** @internal */
    final public function resolveAi(): AiAccess
    {
        if ($this instanceof ManagedResource) {
            return $this->related->resolveAi();
        }
        $declared = $this->ai(new Columns($this->model()));
        if (! $declared->isUndeclared && ! $this->isOfPlugin) {
            return $declared;
        }
        $isOpened = in_array(null, $this->openers(), true);

        return match (true) {
            ! $isOpened => AiAccess::none(),
            $declared->isUndeclared => AiAccess::read(),
            default => $declared,
        };
    }

    /**
     * What the resource opens in the panel's HTTP API, which is nothing unless it says so. A call runs as the user of its
     * token, under the policy, the tenant and the form's rules.
     *
     * @param  Columns<TModel>  $columns
     */
    public function api(Columns $columns): ApiAccess
    {
        return ApiAccess::none();
    }

    /** @internal */
    final public function resolveApi(): ApiAccess
    {
        return $this->api(new Columns($this->model()));
    }

    /** @internal */
    public function hasPages(): bool
    {
        return true;
    }

    /**
     * The resource without some of its columns, which a program may not have whoever its user is.
     *
     * @internal
     *
     * @param  list<string>  $names
     */
    final public function withholding(array $names): static
    {
        $kept = clone $this;
        $kept->withheld = $names;

        return $kept;
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    final public function withheld(): array
    {
        return $this->withheld;
    }

    /**
     * Whether it withholds what the source reads. Without a foreign key, what its relation leads to goes too.
     *
     * @internal
     *
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|Relation<*>|Aggregate|Computed|RelatedTrend  $source
     */
    final public function withholds(string $name, Column|RelatedColumn|Relation|Aggregate|Computed|RelatedTrend $source): bool
    {
        if ($this->withheld === []) {
            return false;
        }
        $relation = match (true) {
            $source instanceof RelatedColumn => $source->relation(),
            $source instanceof Relation => $source->name(),
            default => null,
        };
        $link = $relation === null || ! method_exists($this->model(), $relation) ? null : (new ($this->model()))->{$relation}();

        return array_intersect([$name, ...($link instanceof BelongsTo ? [$link->getForeignKeyName()] : [])], $this->withheld) !== [];
    }

    /** @return class-string<TModel> */
    final public function model(): string
    {
        return $this->model ??= self::guessedModel();
    }

    /**
     * The application's model that the class is named after, or the nearest parent that has one.
     *
     * @return class-string<TModel>
     */
    private static function guessedModel(): string
    {
        $names = array_map(fn (string $class): string => Str::beforeLast(class_basename($class), 'Resource'), array_filter([static::class, ...class_parents(static::class)], fn (string $class): bool => ! str_contains($class, '@anonymous')));
        $guesses = array_map(fn (string $name): string => app()->getNamespace()."Models\\{$name}", array_values(array_filter($names)));
        $model = array_find($guesses, fn (string $guess): bool => is_a($guess, Model::class, true));

        /** @var class-string<TModel> */
        return $model ?? throw new LogicException(static::class.' names no model'.($guesses === [] ? '' : ", and [{$guesses[0]}] is none").'. Declare it on the class, as in `protected string $model = Post::class;`.');
    }

    /**
     * @internal
     *
     * @return RecordStore<TModel>|null
     */
    public function recordStore(): ?RecordStore
    {
        /** @var RecordStore<TModel>|null */
        return $this->recordStore === null ? null : app($this->recordStore);
    }

    /**
     * The page of a manager that `recordSubNavigation()` lists.
     *
     * @param  TModel  $record
     * @param  class-string<RelationManager<*, *>>  $manager
     */
    final public static function relationUrl(Model $record, string $manager): string
    {
        return app(PanelResources::class)->relationUrl(static::class, $record, $manager);
    }

    /**
     * Where a create leads. A page that the user may not open gives way to the edit page, the View page, then the list, and
     * "Create and add another" returns to the create page. Null goes where the panel says.
     *
     * @param  TModel  $record
     */
    public function createPageRedirect(Model $record): ?RedirectPage
    {
        return null;
    }

    /**
     * Where a save of the edit page leads, with the same way round for a page that the user may not open. A section that
     * saves on its own stays there. Null goes where the panel says.
     *
     * @param  TModel  $record
     */
    public function editPageRedirect(Model $record): ?RedirectPage
    {
        return null;
    }

    /** How wide the content of the resource's pages is at most, or null for the panel's width. */
    public function maxContentWidth(): ?Width
    {
        return null;
    }

    /** How many seconds after the user's last change the edit page saves its form by itself, or null for a click on Save alone. */
    public function autosave(): ?int
    {
        return null;
    }

    /** Whether the buttons of the create and edit pages stay in view at the bottom of the window. */
    public function hasStickyFormActions(): bool
    {
        return true;
    }

    /** Whether the View and edit pages lead to the previous and the next record of the list that they were opened from. */
    public function hasRecordNavigation(): bool
    {
        return true;
    }

    /**
     * Other lists of the records, which the list's sub-navigation leads to.
     *
     * @param  Columns<TModel>  $columns
     * @return list<Lens>
     */
    public function lenses(Columns $columns): array
    {
        return [];
    }

    /**
     * @internal
     *
     * @return list<Lens>
     */
    final public function resolveLenses(): array
    {
        return $this->lenses(new Columns($this->model()));
    }

    /**
     * The resource with the lens's list in place of its own.
     *
     * @internal
     */
    final public function through(Lens $lens): static
    {
        $list = clone $this;
        $list->lens = $lens;

        return $list;
    }

    /** @internal */
    final public function lens(): ?Lens
    {
        return $this->lens;
    }

    /**
     * The URL that runs one of the resource's record actions, for a button of a notification. It opens no form, and the
     * run asks the action's own authorization of whoever presses it.
     *
     * @param  TModel  $record
     * @param  class-string<Action<*, *>>  $action
     */
    final public static function runUrl(Model $record, string $action): string
    {
        $resources = app(PanelResources::class);
        $resource = $resources->get(static::class);

        $tenant = app(CurrentTenant::class)->get();
        $tenancy = app(PanelDefinition::class)->tenancy;

        return $resources->url($resource, 'record-action', $record, ['action' => app(ResourceActions::class)->runnable($resource, $action), ...$tenancy->named($tenant === null ? null : $tenancy->keyOf($tenant))]);
    }

    /**
     * What `query()` leaves the user of the request's tenant's records, for a query of your own.
     *
     * @return Builder<TModel>
     */
    final public function scopedQuery(): Builder
    {
        $store = $this->recordStore();
        if ($store !== null) {
            return new StoreQuery($store, app(StoreConnection::class));
        }

        return $this->narrowed((new ($this->model()))->newQuery());
    }

    /**
     * Those of `scopedQuery()` and the ones in the trash, which a record's pages and runs reach.
     *
     * @internal
     *
     * @return Builder<TModel>
     */
    final public function reachedQuery(): Builder
    {
        if ($this->recordStore() !== null) {
            return $this->scopedQuery();
        }
        $query = (new ($this->model()))->newQuery();

        return $this->narrowed($this->hasTrash() ? $query->withoutGlobalScope(SoftDeletingScope::class) : $query);
    }

    /**
     * Whether the user finds the deleted records again. A relation manager shows none.
     *
     * @internal
     */
    final public function hasTrash(): bool
    {
        return ! $this instanceof ManagedResource && $this->recordStore() === null && $this->model()::isSoftDeletable();
    }

    /**
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    private function narrowed(Builder $query): Builder
    {
        // The parent's condition and the tenant's come last, past what `query()` can loosen.
        $query = Eloquent\Conditions::grouped($this->query($query));
        if ($this->lens !== null) {
            $query = Eloquent\Conditions::grouped($this->lens->narrow($query));
        }

        return $this->kept($query);
    }

    /**
     * Whether something beside the tenant keeps records from the resource: its own `query()`, a scope of its model, a lens or
     * the record that holds them.
     *
     * @internal
     *
     * @param  class-string<Model>|null  $holder  The model of a record that the user reaches, which narrows nothing as their parent.
     */
    final public function narrowsQuery(?string $holder = null): bool
    {
        $parent = $this->parentLink()?->getRelated();
        $scopes = array_diff_key((new ($this->model()))->getGlobalScopes(), [SoftDeletingScope::class => true]);

        return $scopes !== [] || $this->lens !== null || ($parent !== null && $parent::class !== $holder) || $this->recordStore() !== null
            || (new ReflectionMethod($this, 'query'))->getDeclaringClass()->getName() !== self::class;
    }

    /**
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    private function kept(Builder $query): Builder
    {
        return app(TenantOwnership::class)->scope($this, $this->keptToParent($query));
    }

    /**
     * Those of the host's own query that the resource reaches, in every lens.
     *
     * @internal
     *
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    final public function scoped(Builder $query): Builder
    {
        return $this->kept(Eloquent\Conditions::narrowed($query, fn (Builder $query): Builder => $this->query($query)));
    }

    /**
     * Without the parent of a URL, those of every parent that the user reaches.
     *
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    private function keptToParent(Builder $query): Builder
    {
        $parents = $this->parentResource;
        $link = $parents === null ? null : $this->parentLink();
        if ($parents === null || $link === null) {
            return $query;
        }
        $column = $query->qualifyColumn($link->getForeignKeyName());
        if ($this->parentRecord !== null) {
            return $query->where($column, $this->parentKey()[$link->getForeignKeyName()]);
        }
        $parents = $parents->scopedQuery();

        return $query->whereIn($column, $parents->select($parents->qualifyColumn($link->getOwnerKeyName()))->toBase()->reorder());
    }

    final public function resolveInfolist(): ?Infolist
    {
        $reader = Reader::current();

        return once(fn (): ?Infolist => $reader->reads(fn (): ?Infolist => $this->infolist(new Columns($this->model()))));
    }

    /** The form that the request shares, which nothing changes. */
    final public function resolveForm(): Form
    {
        $reader = Reader::current();

        return once(fn (): Form => $reader->reads($this->newForm(...)));
    }

    /** @internal A form of the caller's own, whose fields a policy may lock. */
    final public function newForm(): Form
    {
        return $this->form(new Columns($this->model()));
    }

    final public function resolveTable(): Table
    {
        $lens = $this->lens;
        if ($lens === null) {
            return $this->ownTable();
        }
        $reader = Reader::current();

        return once(fn (): Table => $reader->reads(fn (): Table => $this->completed($lens->resolveTable())));
    }

    /** @internal */
    final public function ownTable(): Table
    {
        $reader = Reader::current();

        return once(fn (): Table => $reader->reads(fn (): Table => $this->completed($this->table(new Columns($this->model())))));
    }

    private function completed(Table $table): Table
    {
        return $this->added($table->defaultingTo($this->hasEditPage(), $this->deletes()));
    }

    private function added(Table $table): Table
    {
        return $this->additions === [] ? $table : $table->adding($this->additions());
    }

    private function additions(): ResourceAdditions
    {
        $additions = new ResourceAdditions;
        foreach ($this->additions as $using) {
            ($using->add)($this, $additions);
        }

        return $additions;
    }

    /**
     * @internal
     *
     * @param  list<ResourcesUsing>  $additions
     */
    final public function addUsing(array $additions, bool $isOfPlugin): void
    {
        [$this->additions, $this->isOfPlugin] = [$additions, $isOfPlugin];
    }

    /**
     * @internal
     *
     * @return list<string|null> The plugins that open it to AI, and null for the application.
     */
    final public function openers(): array
    {
        return once(fn (): array => array_values(array_unique(array_map(
            fn (ResourcesUsing $using): ?string => $using->plugin,
            array_filter($this->additions, function (ResourcesUsing $using): bool {
                $additions = new ResourceAdditions;
                ($using->add)($this, $additions);

                return $additions->opensToAi;
            }),
        ))));
    }

    /** @internal */
    final public function resolveGlobalSearch(): ?GlobalSearch
    {
        return $this->globalSearch(new Columns($this->model()));
    }

    /** @internal */
    final public function resolveExporter(): ?Exporter
    {
        $reader = Reader::current();

        return once(fn (): ?Exporter => $reader->reads(fn (): ?Exporter => $this->export(new Columns($this->model()))));
    }

    /** @internal */
    final public function resolveImporter(): ?Importer
    {
        $reader = Reader::current();

        return once(fn (): ?Importer => $reader->reads(fn (): ?Importer => $this->import(new Columns($this->model()))));
    }

    /**
     * @internal
     *
     * @return list<Item|class-string<HasDefinition<*, *>>>
     */
    final public function resolveHeaderActions(Page $page): array
    {
        return match ($page) {
            Page::Index => [...$this->indexHeaderActions(), ...$this->additions()->headerActions],
            Page::Create => $this->createHeaderActions(),
            Page::View => [...$this->viewHeaderActions(new Columns($this->model())), ...$this->additions()->recordHeaderActions],
            Page::Edit => [...$this->editHeaderActions(new Columns($this->model())), ...$this->additions()->recordHeaderActions],
        };
    }

    /** @return Column<TModel, mixed>|null */
    final public function resolveRecordTitle(): ?Column
    {
        return $this->recordTitle(new Columns($this->model()));
    }

    /** @return Column<TModel, int>|null */
    final public function resolveVersion(): ?Column
    {
        return $this->version(new Columns($this->model()));
    }

    /** @return Relation<BelongsTo<*, *>|BelongsToMany<*, *, *, *>>|null */
    final public function resolveTenantOwnershipRelationship(): ?Relation
    {
        // A nested record is of its parent's tenant.
        return $this->tenantOwnershipRelationship(new Columns($this->model())) ?? ($this->isScopedToTenant() ? $this->resolveParentRelationship() : null);
    }

    /**
     * Whether the resource itself names what holds its tenant, which a nested one leaves to its parent.
     *
     * @internal
     */
    final public function namesTenant(): bool
    {
        $own = $this instanceof ManagedResource ? $this->related : $this;

        return $own->tenantOwnershipRelationship(new Columns($own->model)) !== null;
    }

    /** @return Relation<BelongsTo<*, *>>|null */
    final public function resolveParentRelationship(): ?Relation
    {
        return $this->parentRelationship(new Columns($this->model()));
    }

    private function deletes(): bool
    {
        $store = $this->recordStore();

        return $store === null || $store instanceof DeletesRecords;
    }

    private function hasTab(Page $page): bool
    {
        return array_any($this->recordSubNavigation(), fn (SubNavigationPage $tab): bool => $tab->page === $page);
    }

    /** Whether the host has a method of its own in place of the one here. */
    private function declares(string $method): bool
    {
        return (new ReflectionMethod($this, $method))->getDeclaringClass()->getName() !== self::class;
    }

    private function name(): Name
    {
        return new Name(class_basename($this->model()));
    }
}
