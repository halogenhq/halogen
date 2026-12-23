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
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Http\ResourceActions;
use Halogen\I18n\Words;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Support\Name;
use Halogen\Table\Table;
use Halogen\Tenancy\TenantOwnership;
use Halogen\Widgets\NoFilters;
use Halogen\Widgets\Placement;
use Halogen\Widgets\Widget;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

/**
 * @template TModel of Model
 */
abstract class Resource
{
    /** @use HasWriteHooks<TModel> */
    use HasWriteHooks;

    /** @var class-string<TModel> */
    protected string $model;

    /** @param Columns<TModel> $columns */
    abstract public function form(Columns $columns): Form;

    /** @param Columns<TModel> $columns */
    abstract public function table(Columns $columns): Table;

    /** The resource's place in the panel's URLs. */
    public function slug(): string
    {
        return $this->name()->slug();
    }

    public function modelLabel(): string
    {
        return Words::text($this->name()->modelLabel());
    }

    public function pluralModelLabel(): string
    {
        return Words::text($this->name()->pluralModelLabel());
    }

    public function navigationLabel(): string
    {
        return Words::text($this->name()->navigationLabel());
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

    /** Whether the list creates and edits the records in a modal, and they have no pages of their own. */
    public function isSimple(): bool
    {
        return false;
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
     * @return list<class-string<RelationManager<*, *>>|RelationGroup>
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
     * Edit, unless the record's tabs lead to its edit page.
     *
     * @param  Columns<TModel>  $columns
     * @return list<Item|class-string<Action<*, *>|ResourceAction<*, *>>>
     */
    public function viewHeaderActions(Columns $columns): array
    {
        return $this->hasTab(Page::Edit) ? [] : [EditAction::make()];
    }

    /**
     * Delete, after View unless the record's tabs lead to its View page.
     *
     * @param  Columns<TModel>  $columns
     * @return list<Item|class-string<Action<*, *>|ResourceAction<*, *>>>
     */
    public function editHeaderActions(Columns $columns): array
    {
        return [...($this->hasTab(Page::View) ? [] : [ViewAction::make()]), DeleteAction::make()];
    }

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

    /** @return class-string<TModel> */
    final public function model(): string
    {
        return $this->model;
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
     * The URL that runs one of the resource's record actions, for a button of a notification. It opens no form, and the
     * run asks the action's own authorization of whoever presses it.
     *
     * @param  TModel  $record
     * @param  class-string<Action<*, *>>  $action
     */
    final public static function runUrl(Model $record, string $action): string
    {
        return app(ResourceActions::class)->runUrl(app(PanelResources::class)->get(static::class), $record, $action);
    }

    /**
     * What `query()` leaves the user of the request's tenant's records, for a query of your own.
     *
     * @return Builder<TModel>
     */
    final public function scopedQuery(): Builder
    {
        /** @var TModel $model */
        $model = new $this->model;
        /** @var Builder<TModel> $query */
        $query = $this->query($model->newQuery());

        // The tenant's condition comes last, past what `query()` can loosen.
        return app(TenantOwnership::class)->scope($this, Eloquent\Conditions::grouped($query));
    }

    final public function resolveForm(): Form
    {
        return $this->form(new Columns($this->model));
    }

    final public function resolveTable(): Table
    {
        return $this->table(new Columns($this->model));
    }

    /**
     * @internal
     *
     * @return list<Item|class-string<HasDefinition<*, *>>>
     */
    final public function resolveHeaderActions(Page $page): array
    {
        return match ($page) {
            Page::Index => $this->indexHeaderActions(),
            Page::Create => $this->createHeaderActions(),
            Page::View => $this->viewHeaderActions(new Columns($this->model)),
            Page::Edit => $this->editHeaderActions(new Columns($this->model)),
        };
    }

    /** @return Column<TModel, mixed>|null */
    final public function resolveRecordTitle(): ?Column
    {
        return $this->recordTitle(new Columns($this->model));
    }

    /** @return Column<TModel, int>|null */
    final public function resolveVersion(): ?Column
    {
        return $this->version(new Columns($this->model));
    }

    /** @return Relation<BelongsTo<*, *>|BelongsToMany<*, *, *, *>>|null */
    final public function resolveTenantOwnershipRelationship(): ?Relation
    {
        return $this->tenantOwnershipRelationship(new Columns($this->model));
    }

    private function hasTab(Page $page): bool
    {
        return array_any($this->recordSubNavigation(), fn (SubNavigationPage $tab): bool => $tab->page === $page);
    }

    private function name(): Name
    {
        return new Name(class_basename($this->model));
    }
}
