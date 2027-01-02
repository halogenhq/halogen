<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Page as HeaderPage;
use Halogen\Eloquent\MisplacedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Export\Exporter;
use Halogen\Form\FileUpload;
use Halogen\Form\FormTree;
use Halogen\Form\OptionSettings;
use Halogen\Http\PageResource;
use Halogen\Http\RecordForm;
use Halogen\Imports\Importer;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Relations\RegisteredManager;
use Halogen\Table\Tab as ListTab;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Database\Eloquent\Model;
use LogicException;
use ReflectionProperty;
use TypeError;

/**
 * A resource beside its form, its table and its actions: its place, its tenant, its version and what it sends and reads.
 *
 * @internal
 */
final readonly class ResourceProblems
{
    // What a record's own paths take after its key.
    public const array RECORD_SEGMENTS = ['create', 'edit', 'record-view', 'peek', 'action-modal', 'action-downloads', 'actions', 'fields', 'relations'];

    public function __construct(private DeclarationCheck $check) {}

    /** @param \Halogen\Resource<Model> $resource */
    public function lens(Resource $resource): void
    {
        $at = DeclarationCheck::at($resource);
        $name = $resource->lens()->name ?? '';
        if ($resource->parentResource() !== null) {
            $this->check->problems[] = "{$at}: the list of a nested resource is a page of its parent, so it has no lenses. Give its table a tab.";
        }
        $this->recordSegment($at, $resource, $name);
        $ability = $resource->lens()?->ability;
        if ($ability !== null) {
            $this->check->abilities->ability($at, $resource->model(), $ability, takesRecord: false);
        }
        foreach ([...$this->check->declared, ...$this->check->declaredPages] as $other) {
            if ($other->parentResource() !== null && $other->parentResource()::class === $resource::class && $other->slug() === $name) {
                $this->check->problems[] = "{$at} has the slug of ".($other instanceof PageResource ? $other->declaredClass() : $other::class).', whose routes are under a record of the same resource. Name it otherwise.';
            }
        }
        try {
            if ($resource->resolveTable()->columns === []) {
                $this->check->problems[] = "{$at} has no columns: give it some with `table()`.";
            }
            if (array_any($resource->ownTable()->tabs, fn (ListTab $tab): bool => $tab->name === $name)) {
                $this->check->problems[] = "{$at} has the name of a tab of the list. Name it otherwise.";
            }
        } catch (TypeError) {
            // `each()` says which column it is.
        }
        $this->check->fields->each($resource, 'table', fn (): array => [...($table = $resource->resolveTable())->columns, ...$table->filters]);
        $this->check->tables->list($resource);
        $this->check->actions->actions($resource);
    }

    /**
     * Every other check reads the model's columns, which Laravel can't do by a key that isn't text.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function hasKey(Resource $resource): bool
    {
        // A model over a key of several columns names none, or gets an array from a package.
        $key = (new ReflectionProperty(Model::class, 'primaryKey'))->getValue(new ($resource->model()));
        if (is_string($key) && $key !== '') {
            return true;
        }
        $this->check->problems[] = DeclarationCheck::at($resource).": {$resource->model()} has no key of one column, by which the panel finds a record. Add a column such as an ID to its table, and name it in \$primaryKey.";

        return false;
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function tenant(Resource $resource): void
    {
        $at = DeclarationCheck::at($resource);
        try {
            $owner = $resource->resolveTenantOwnershipRelationship()?->name();
            if ($this->check->tenants !== null && $resource->isScopedToTenant() && $resource->recordStore() === null) {
                TenantOwnership::path($resource, $this->check->tenants, $this->check->declared);
            }
        } catch (LogicException|TypeError $error) {
            $this->check->problems[] = "{$at}: ".MisplacedColumn::reason($error, $resource);

            return;
        }
        if ($this->check->tenants === null && $resource->namesTenant()) {
            $this->check->problems[] = "{$at}: its records belong to a tenant through {$owner}(), and the panel has no tenants. Name them with `tenant()`.";
        }
        if ($owner !== null && ! $resource->isScopedToTenant()) {
            $this->check->problems[] = "{$at}: it names what holds its tenant, {$owner}(), and shares its records between the tenants. Keep one of the two.";
        }
        // A field that chooses one of the model's records asks the first.
        $first = array_find($this->check->declared, fn (Resource $other): bool => $other->model() === $resource->model());
        if ($this->check->tenants !== null && $first !== null && $first->isScopedToTenant() !== $resource->isScopedToTenant()) {
            $this->check->problems[] = "{$at}: it and ".$first::class." share a model, and only one of them keeps to the tenant's records.";
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function nesting(Resource $resource): void
    {
        $parent = $resource->parentResource();
        if ($parent === null) {
            return;
        }
        $at = $resource::class;
        if ($resource->isSimple()) {
            $this->check->problems[] = "{$at}: a nested resource has pages of its own, so it can't be simple.";
        }
        if ($resource->cluster() !== null) {
            $this->check->problems[] = "{$at}: its pages go under those of ".$parent::class.", so it can't join the cluster {$resource->cluster()} too.";
        }
        $this->recordSegment($at, $parent, $resource->slug());
    }

    /**
     * Refuses a place under a record that another of its pages has.
     *
     * @param  \Halogen\Resource<Model>  $resource  The record's.
     */
    public function recordSegment(string $at, Resource $resource, string $slug): void
    {
        $taken = [
            ...array_fill_keys(self::RECORD_SEGMENTS, 'the panel'),
            ...array_map(fn (RegisteredManager $one): string => $one->manager::class, array_column(array_map(fn (RegisteredManager $one): array => [$one->slug(), $one], $this->check->relationManagers->pages($resource)), 1, 0)),
        ];
        if (isset($taken[$slug])) {
            $this->check->problems[] = "{$at} has the slug [{$slug}], which {$taken[$slug]} has under a record of ".$resource::class.'. Give it a `slug()` of its own.';
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function version(Resource $resource): void
    {
        $column = $resource->resolveVersion();
        if ($column === null) {
            return;
        }
        $at = DeclarationCheck::at($resource)."::version(): [{$column->name()}]";
        if (! $resource->hasVersionCheck()) {
            $this->check->problems[] = "{$at} counts the saves, which hasVersionCheck() doesn't check. Remove one of them.";
        }
        if ($column->model() !== $resource->model()) {
            $this->check->problems[] = "{$at} names a column of {$column->model()}, but the resource's model is {$resource->model()}. Take it from the method's argument.";

            return;
        }
        $this->check->columns->column($at, new ($resource->model()), $column->name(), [ValueKind::Number]);
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function transfers(Resource $resource): void
    {
        $at = DeclarationCheck::at($resource).'::globalSearch()';
        try {
            foreach ($resource->resolveGlobalSearch()->columns ?? [] as $column) {
                $this->check->tables->named($resource, $at, $column, isSearched: true);
            }
        } catch (LogicException|TypeError $error) {
            $this->check->problems[] = "{$at}: ".MisplacedColumn::reason($error, $resource);
        }
        foreach (['export' => $resource->resolveExporter(...), 'import' => $resource->resolveImporter(...)] as $transfer => $resolve) {
            $at = DeclarationCheck::at($resource)."::{$transfer}()";
            try {
                $declared = $resolve();
            } catch (LogicException|TypeError $error) {
                $this->check->problems[] = "{$at}: ".MisplacedColumn::reason($error, $resource);

                continue;
            }
            if ($declared instanceof Exporter) {
                $this->check->exports->exporter($at, $resource, $declared);
            } elseif ($declared instanceof Importer) {
                $this->check->imports->importer($at, $resource, $declared);
            }
            if ($declared?->options !== null) {
                $this->check->actions->action($resource, "{$at}: options()", $declared->options, isPlaced: true);
                foreach ($declared->options->fields as $field) {
                    if ($field instanceof FileUpload || RecordForm::isCurrentPassword($field)) {
                        $this->check->problems[] = "{$at}: options() asks for [{$field->name()}], and a queue keeps neither a file nor a password.";
                    }
                }
                foreach (FormTree::declared($declared->options->fields) as $place => $field) {
                    if (array_any(OptionSettings::of($field), fn (OptionSettings $settings): bool => $settings->createsOption || $settings->editsOption)) {
                        $this->check->problems[] = "{$at}: options() can't open an option form from [{$place}]. Drop createOptionForm() and editOptionForm().";
                    }
                }
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function subNavigation(Resource $resource): void
    {
        $at = DeclarationCheck::at($resource).'::recordSubNavigation()';
        foreach ($resource->recordSubNavigation() as $page) {
            $nested = $page->nested === null ? null : $this->check->declared[$page->nested] ?? null;
            if ($page->nested !== null && ($nested === null || $nested->parentResource() !== $resource)) {
                $this->check->problems[] = "{$at}: {$page->nested} isn't nested under this resource. Name the relation with `parentRelationship()`, and register both.";
            }
        }
        foreach ($resource->recordSubNavigation() as $page) {
            if ($page->own !== null && ($resource->isSimple() || $resource->parentResource() !== null)) {
                $this->check->problems[] = "{$at}: {$page->own} is a page of a record, which a ".($resource->isSimple() ? 'simple' : 'nested').' resource has no place for.';
            }
        }
        $pages = array_map(fn (SubNavigationPage $page): string => $page->own ?? $page->manager ?? $page->nested ?? (string) $page->page?->name, $resource->recordSubNavigation());
        foreach (array_unique(array_diff_key($pages, array_unique($pages))) as $page) {
            $this->check->problems[] = "{$at} lists the page [{$page}] twice.";
        }
        foreach (self::leftOut($resource) as [$page, , $method]) {
            if (in_array($page->name, $pages, true)) {
                $this->check->problems[] = "{$at} lists the page that {$method}() leaves out. Remove one of the two.";
            }
        }
        if (in_array(HeaderPage::Edit->name, $pages, true) && $resource->isSimple()) {
            $this->check->problems[] = "{$at}: a simple resource has no edit page.";
        }
    }

    /**
     * The pages of a record that the resource has none of.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<array{HeaderPage, string, string}> With the name of the action that opens it, and of the method that says so.
     */
    public static function leftOut(Resource $resource): array
    {
        return [
            ...($resource->hasEditPage() ? [] : [[HeaderPage::Edit, 'edit', 'hasEditPage']]),
            ...($resource->hasViewPage() ? [] : [[HeaderPage::View, 'view', 'hasViewPage']]),
        ];
    }
}
