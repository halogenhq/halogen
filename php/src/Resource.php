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
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\I18n\Words;
use Halogen\Navigation\JoinsCluster;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Support\Name;
use Halogen\Table\Table;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

/**
 * @template TModel of Model
 */
abstract class Resource
{
    use JoinsCluster;

    /** @var class-string<TModel> */
    protected string $model;

    /** @param Columns<TModel> $columns */
    abstract public function form(Columns $columns): Form;

    /** @param Columns<TModel> $columns */
    abstract public function table(Columns $columns): Table;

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

    /** Whether the list creates and edits the records in a modal. Their View page stays, where the policy has `view()`. */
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

    /**
     * Changes the values that the edit page's form starts with.
     *
     * @param  TModel  $record
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    public function mutateBeforeFill(Model $record, array $attributes): array
    {
        return $attributes;
    }

    /**
     * Changes the validated values before they fill a new record.
     *
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    public function mutateBeforeCreate(array $attributes): array
    {
        return $attributes;
    }

    /**
     * Changes the validated values before they fill the record.
     *
     * @param  TModel  $record
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    public function mutateBeforeSave(Model $record, array $attributes): array
    {
        return $attributes;
    }

    /**
     * Each hook runs in the write's transaction, which an exception rolls back.
     *
     * @param  TModel  $record
     */
    public function beforeCreate(Model $record): void {}

    /** @param TModel $record */
    public function afterCreate(Model $record): void {}

    /** @param TModel $record The record with its changes, which it hasn't saved yet. */
    public function beforeSave(Model $record): void {}

    /** @param TModel $record */
    public function afterSave(Model $record): void {}

    /** @param TModel $record */
    public function beforeDelete(Model $record): void {}

    /** @param TModel $record */
    public function afterDelete(Model $record): void {}

    /**
     * The list's URL in the panel of the request, under its tenant.
     *
     * @param  array<string, mixed>  $query
     */
    final public static function indexUrl(array $query = []): string
    {
        return self::pageUrl('index', query: $query);
    }

    /** @param array<string, mixed> $query What the form starts with goes in `fill`, as in `['fill' => ['post_id' => $post->id]]`. */
    final public static function createUrl(array $query = []): string
    {
        return self::pageUrl('create', query: $query);
    }

    final public static function viewUrl(Model $record): string
    {
        return self::pageUrl('show', $record);
    }

    final public static function editUrl(Model $record): string
    {
        return self::pageUrl('edit', $record);
    }

    /** @param array<string, mixed> $query */
    private static function pageUrl(string $verb, ?Model $record = null, array $query = []): string
    {
        $resources = app(PanelResources::class);

        return $resources->url($resources->get(static::class), $verb, $record, $query, isAbsolute: true);
    }

    /** @return class-string<TModel> */
    final public function model(): string
    {
        return $this->model;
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

    final public function resolveInfolist(): ?Infolist
    {
        return $this->infolist(new Columns($this->model));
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
