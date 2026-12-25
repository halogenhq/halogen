<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Accounts\AccountResource;
use Halogen\Accounts\Login;
use Halogen\Accounts\Registration;
use Halogen\Action\ActionKind;
use Halogen\Action\AssociateAction;
use Halogen\Action\AttachAction;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\BuiltinAction;
use Halogen\Action\ClientAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DeleteAction;
use Halogen\Action\DetachAction;
use Halogen\Action\DetachBulkAction;
use Halogen\Action\DissociateAction;
use Halogen\Action\DissociateBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\FormAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\ImpersonateAction;
use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Action\Item;
use Halogen\Action\LinkAction;
use Halogen\Action\NoInput;
use Halogen\Action\Page as HeaderPage;
use Halogen\Action\PageAction;
use Halogen\Action\ReplicateAction;
use Halogen\Action\SaveSectionAction;
use Halogen\Action\TransferAction;
use Halogen\Action\UrlAction;
use Halogen\Appearance\CustomColors;
use Halogen\Broadcasting\Channels;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Entries\Entry;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\ProgressEntry;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TextEntry;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;
use Halogen\Export\Format;
use Halogen\Export\Xlsx;
use Halogen\Files\FileStorage;
use Halogen\Files\HoldsFiles;
use Halogen\Files\TakesUploads;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Condition;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\FormTree;
use Halogen\Form\ItemForm;
use Halogen\Form\Layout;
use Halogen\Form\ListField;
use Halogen\Form\MorphKey;
use Halogen\Form\OfferedRecords;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Form\RichEditor;
use Halogen\Form\Select;
use Halogen\Form\Shown;
use Halogen\Form\Step;
use Halogen\Http\AssetModules;
use Halogen\Http\DashboardFilters;
use Halogen\Http\FieldOptions;
use Halogen\Http\ListSearch;
use Halogen\Http\NoRecord;
use Halogen\Http\PageResource;
use Halogen\Http\Pages\OfRecord;
use Halogen\Http\PanelActionsPage;
use Halogen\Http\RecordForm;
use Halogen\Http\ResourceActions;
use Halogen\Http\SourceResource;
use Halogen\Imports\Importer;
use Halogen\Imports\Imports;
use Halogen\Navigation\SubNavigationPage;
use Halogen\RelatedValues\ImportsValue;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\NestedManager;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Runs\ActionQueue;
use Halogen\Schema\Expr;
use Halogen\Schema\Operation;
use Halogen\Schema\RichEditorTool;
use Halogen\Schema\SearchMode;
use Halogen\Stores\DeletesRecords;
use Halogen\Stores\StoreProblems;
use Halogen\Support\DrawnByHost;
use Halogen\Support\OpenSpout;
use Halogen\Support\Responsive;
use Halogen\Table\Column;
use Halogen\Table\Computed;
use Halogen\Table\CustomFilter;
use Halogen\Table\EditableColumn;
use Halogen\Table\Filter;
use Halogen\Table\FormFilter;
use Halogen\Table\ProgressColumn;
use Halogen\Table\QueryBuilder;
use Halogen\Table\SelectColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\Sort;
use Halogen\Table\Tab as ListTab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TrashedFilter;
use Halogen\Tenancy\Tenant;
use Halogen\Tenancy\TenantOwnership;
use Halogen\Transfers\TransferProblems;
use Halogen\Widgets\CalendarWidget;
use Halogen\Widgets\Placement;
use Halogen\Widgets\RelatedTrend;
use Halogen\Widgets\ResourceWidget;
use Halogen\Widgets\WidgetProps;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;
use Illuminate\Contracts\Container\BindingResolutionException;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\HasManyThrough;
use Illuminate\Database\Eloquent\Relations\HasOne;
use Illuminate\Database\Eloquent\Relations\MorphMany;
use Illuminate\Database\Eloquent\Relations\MorphOne;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Database\Eloquent\Relations\Relation as EloquentRelation;
use Illuminate\Database\QueryException;
use Illuminate\Support\Str;
use Inertia\LiveProp;
use InvalidArgumentException;
use LogicException;
use ReflectionMethod;
use Throwable;
use TypeError;

final class Declarations
{
    // What a record's own paths take after its key.
    private const array RECORD_SEGMENTS = ['create', 'edit', 'record-view', 'peek', 'action-modal', 'action-downloads', 'actions', 'fields', 'relations'];

    /** @var list<string> */
    private array $problems = [];

    private bool $readsTables = false;

    /** @var array<string, array<string, array{type_name: string, type: string, nullable: bool}>> The columns of each table that the check read. */
    private array $tables = [];

    /** @var array<PageResource> */
    private array $pages = [];

    /** @var array<\Halogen\Resource<Model>> */
    private array $resources = [];

    /** @var class-string<Model&Tenant>|null */
    private ?string $tenants = null;

    /** @var list<array{string, string, bool, array<string, mixed>}> Where each component of the host's shows, its name, whether it's a page, and the props that it always gets. */
    private array $drawn = [];

    private bool $hasUploads = false;

    /** @var list<string>|null */
    private ?array $colors = null;

    /** @var list<string> */
    private array $missing = [];

    private ?string $impersonated = null;

    /** @var \Halogen\Resource<Model>|null What the request serves, while it is checked. */
    private ?Resource $served = null;

    /** @var array<string, int> Where each queued action is, with the seconds that a job of it takes at most. */
    private array $queued = [];

    public function __construct(private readonly Gate $gate, private readonly ResourceActions $actions, private readonly RelationManagers $managers, private readonly TransferProblems $transfers) {}

    /**
     * What the models declare in PHP, with no query.
     *
     * @param  iterable<Resource<*>>  $resources
     * @param  class-string<Model&Tenant>|null  $tenants
     * @param  list<string>  $problems  Those of the panel's own settings.
     * @param  string|null  $filesDisk  Where the panel's uploads wait.
     * @param  bool  $hasBell  Whether the panel tells its users how a queued action ended.
     * @param  list<string>|null  $colors  The names of those that the panel registers.
     * @param  string|null  $impersonated  The model of the users whom an ImpersonateAction may act as.
     * @param  string|null  $served  The key of the resource that the request serves, whose misspelt columns its tables tell.
     *
     * @throws InvalidDeclarations
     */
    public function check(iterable $resources, ?string $tenants = null, array $problems = [], ?AssetModules $modules = null, ?string $filesDisk = null, bool $hasBell = true, bool $allowsPublicDisk = false, ?array $colors = null, ?string $impersonated = null, ?string $served = null): void
    {
        $this->readsTables = false;
        $this->run([...$resources], $tenants, $problems, $modules, $filesDisk, $hasBell, $allowsPublicDisk, $colors, $impersonated, $served);
    }

    /**
     * The columns of the migrated database too.
     *
     * @param  iterable<Resource<*>>  $resources
     * @param  class-string<Model&Tenant>|null  $tenants
     * @param  list<string>  $problems  Those of the panel's own settings.
     * @param  string|null  $filesDisk  Where the panel's uploads wait.
     * @param  bool  $hasBell  Whether the panel tells its users how a queued action ended.
     * @param  list<string>|null  $colors  The names of those that the panel registers.
     * @param  string|null  $impersonated  The model of the users whom an ImpersonateAction may act as.
     *
     * @throws InvalidDeclarations
     */
    public function checkWithSchema(iterable $resources, ?string $tenants = null, array $problems = [], ?AssetModules $modules = null, ?string $filesDisk = null, bool $hasBell = true, bool $allowsPublicDisk = false, ?array $colors = null, ?string $impersonated = null): void
    {
        $this->readsTables = true;
        $this->run([...$resources], $tenants, $problems, $modules, $filesDisk, $hasBell, $allowsPublicDisk, $colors, $impersonated);
    }

    /**
     * @param  array<Resource<*>>  $resources
     * @param  class-string<Model&Tenant>|null  $tenants
     * @param  list<string>  $problems
     * @param  list<string>|null  $colors
     */
    private function run(array $resources, ?string $tenants, array $problems, ?AssetModules $modules, ?string $filesDisk, bool $hasBell, bool $allowsPublicDisk, ?array $colors, ?string $impersonated, ?string $served = null): void
    {
        /** @var array<\Halogen\Resource<Model>> $resources */
        $pages = array_filter($resources, fn (Resource $resource): bool => $resource instanceof PageResource);
        $lenses = array_filter($resources, fn (Resource $resource): bool => $resource->lens() !== null);
        $accounts = array_filter($resources, fn (Resource $resource): bool => $resource instanceof AccountResource);
        $resources = array_diff_key($resources, $pages, $lenses, $accounts);
        $this->impersonated = $impersonated;
        [$this->problems, $this->resources, $this->pages, $this->tenants, $this->drawn, $this->hasUploads, $this->queued, $this->colors, $this->missing] = [$problems, $resources, $pages, $tenants, [], false, [], $colors, []];
        [$checked, $this->tables] = [$this->readsTables, []];
        foreach ($resources as $class => $resource) {
            // The records of a store have no table whose columns to check.
            $this->readsTables = $checked && $resource->recordStore() === null;
            $this->served = $class === $served && $resource->recordStore() === null ? $resource : null;
            $this->policy($resource);
            $this->tenant($resource);
            $this->nesting($resource);
            $this->version($resource);
            if (($resource->autosave() ?? 1) < 1) {
                $this->problems[] = $resource::class.'::autosave() needs a second at least.';
            }
            if ($this->each($resource, 'form', fn (): array => $resource->resolveForm()->fields)) {
                $this->form($resource::class.'::form()', $resource, $resource->resolveForm(), isPage: true);
            }
            $this->infolist($resource);
            $this->each($resource, 'table', fn (): array => [...($table = $resource->resolveTable())->columns, ...$table->filters]);
            $this->list($resource);
            $this->subNavigation($resource);
            $this->actions($resource);
            $this->transfers($resource);
            $this->managers($resource);
            $this->widgetsOf($resource);
        }
        $this->readsTables = $checked;
        foreach ($lenses as $name => $lens) {
            $this->served = $name === $served && $lens->recordStore() === null ? $lens : null;
            $this->lens($lens);
        }
        $this->served = null;
        array_map($this->page(...), $pages);
        array_map($this->accountPage(...), $accounts);
        if ($filesDisk !== null) {
            $this->filesDisk($filesDisk, $allowsPublicDisk);
        }
        if ($modules !== null) {
            $this->unlistedComponents($modules);
        }
        $this->queue($hasBell);
        if ($this->problems !== []) {
            throw new InvalidDeclarations(array_values(array_unique($this->problems)), $this->missing);
        }
    }

    /** What the queued actions need around them. */
    private function queue(bool $hasBell): void
    {
        if ($this->queued === []) {
            return;
        }
        $first = array_key_first($this->queued);
        if (! $hasBell) {
            $this->problems[] = "{$first} runs on the queue, and tells its user how it ended under the bell: add databaseNotifications() to the panel.";
        }
        $connection = config()->string('queue.default');
        $retryAfter = config("queue.connections.{$connection}.retry_after");
        foreach ($this->queued as $at => $timeout) {
            if (is_int($retryAfter) && $timeout >= $retryAfter) {
                $this->problems[] = "{$at} may run for {$timeout} seconds, and the queue [{$connection}] takes its job for lost after {$retryAfter}: raise the connection's `retry_after`.";
            }
        }
        if ($this->readsTables) {
            $this->problems = array_values(array_unique([...$this->problems, ...$this->transfers->batches()]));
        }
    }

    /** What a page would show as a placeholder, since no module registers its component. */
    private function unlistedComponents(AssetModules $modules): void
    {
        foreach (array_unique(array_map(fn (array $drawn): array => array_slice($drawn, 0, 3), $this->drawn), SORT_REGULAR) as [$at, $component, $isPage]) {
            if (! $modules->lists($component, $isPage)) {
                $this->problems[] = "{$at} shows the component [{$component}], which no module of assetModules() lists: register it in one, and name it in the module's ".($isPage ? 'pages()' : 'components()').'.';
            }
        }
    }

    /**
     * What `props()` gives the components of the resources that the last check read.
     *
     * @internal
     *
     * @return list<array{at: string, component: string, props: array<string, mixed>}>
     */
    public function shownProps(): array
    {
        return array_map(fn (array $drawn): array => ['at' => $drawn[0], 'component' => $drawn[1], 'props' => $drawn[3]], array_values(array_filter($this->drawn, fn (array $drawn): bool => ! $drawn[2])));
    }

    private function colors(string $at, object $declared): void
    {
        foreach ($this->colors === null ? [] : array_diff(CustomColors::in($declared), $this->colors) as $name) {
            $this->problems[] = "{$at} names the color [{$name}], which the panel doesn't have. Add it to its colors() with `register('{$name}', '#0d9488')`.";
        }
    }

    /** @param list<object> $parts */
    private function drawn(string $at, array $parts): void
    {
        foreach ($parts as $part) {
            if ($part instanceof DrawnByHost) {
                $this->drawn[] = [$at, $part->component, false, $part->props];
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function lens(Resource $resource): void
    {
        $at = self::at($resource);
        $name = $resource->lens()->name ?? '';
        if ($resource->parentResource() !== null) {
            $this->problems[] = "{$at}: the list of a nested resource is a page of its parent, so it has no lenses. Give its table a tab.";
        }
        $this->recordSegment($at, $resource, $name);
        foreach ([...$this->resources, ...$this->pages] as $other) {
            if ($other->parentResource() !== null && $other->parentResource()::class === $resource::class && $other->slug() === $name) {
                $this->problems[] = "{$at} has the slug of ".($other instanceof PageResource ? $other->declaredClass() : $other::class).', whose routes are under a record of the same resource. Name it otherwise.';
            }
        }
        try {
            if ($resource->resolveTable()->columns === []) {
                $this->problems[] = "{$at} has no columns: give it some with `table()`.";
            }
            if (array_any($resource->ownTable()->tabs, fn (ListTab $tab): bool => $tab->name === $name)) {
                $this->problems[] = "{$at} has the name of a tab of the list. Name it otherwise.";
            }
        } catch (TypeError) {
            // `each()` says which column it is.
        }
        $this->each($resource, 'table', fn (): array => [...($table = $resource->resolveTable())->columns, ...$table->filters]);
        $this->list($resource);
        $this->actions($resource);
    }

    private function page(PageResource $resource): void
    {
        $page = $resource->page;
        $at = $resource->declaredClass();
        $takesRecord = $page instanceof OfRecord;
        $this->ability("{$at}::ability()", self::gated($resource), $page->ability(), takesRecord: $takesRecord);
        $holder = $resource->parentResource();
        if ($holder !== null) {
            $this->recordSegment($at, $holder, $resource->slug());
        }
        $places = match (true) {
            ! $page instanceof PanelActionsPage => "{$at}::headerActions()",
            $page->slug() === 'user-menu' => 'userMenuItems()',
            $page->slug() === 'tenant-menu' => 'tenantMenuItems()',
            default => 'a multi-factor authentication provider',
        };
        try {
            $bound = $this->actions->ofHeader($resource, HeaderPage::Index)->all();
        } catch (LogicException|TypeError|BindingResolutionException $error) {
            $bound = [];
            $this->problems[] = "{$places}: {$error->getMessage()}";
        }
        foreach ($bound as $action) {
            $this->action($resource, "{$places}: [{$action->name}]", $action, in_array($action->kind, [ActionKind::Resource, ActionKind::PageUrl], true));
        }
        foreach (self::twice(array_map(fn (BoundAction $action): string => $action->name, $bound)) as $name) {
            $this->problems[] = "{$places}: two actions are [{$name}]. Give one a name() of its own.";
        }
        $this->keys("{$places}: the page's", $bound, $page instanceof FormPage ? ['mod+s' => 'saves the form'] : []);
        if ($page instanceof CustomPage) {
            $this->customPage($page);
        } elseif ($page instanceof Page) {
            $this->formPage($resource, $page);
        } elseif ($page instanceof Dashboard) {
            $this->dashboard($resource, $page);
        }
    }

    private function accountPage(AccountResource $resource): void
    {
        $at = $resource->page::class.'::form()';
        /** @var class-string<Input> $data */
        $data = $resource->page->data();
        try {
            $form = $resource->resolveForm();
        } catch (TypeError $error) {
            $this->problems[] = "{$at}: {$error->getMessage()}";

            return;
        }
        $this->form($at, $resource, $form, isModal: true);
        foreach ($form->fields as $field) {
            $name = "{$at}: ".class_basename($field)." [{$field->name()}]";
            $this->input($resource, $name, $data, $form->fields, $field);
            if ($field->column instanceof RelatedColumn || $field->afterStateUpdated !== null || FieldOptions::offers($field)) {
                $this->problems[] = "{$name} asks the panel for more while a guest fills it in, which this page doesn't answer: give it its choices and keep it from running anything.";
            }
        }
        $names = array_map(fn (Field $field): string => $field->name(), $form->fields);
        if ($resource->page instanceof Registration) {
            $taken = array_intersect(['password', 'password_confirmation'], $names);
            if ($taken !== []) {
                $this->problems[] = "{$at} has [".implode('] and [', $taken).'], which the panel asks for itself below the form.';
            }
        }
        $isLogin = $resource->page instanceof Login;
        $missing = array_diff(match (true) {
            $isLogin => [$resource->page::loginField(), 'password'],
            $resource->page instanceof Registration => [$resource->page::loginField()],
            default => [],
        }, $names);
        if ($missing !== []) {
            $this->problems[] = "{$at} has no field [".implode('], [', $missing).'], which the panel logs users in with.';
        }
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", InputClass::problems($data, $form->fields, isMounted: $isLogin)));
    }

    private function customPage(CustomPage $page): void
    {
        $at = $page::class;
        if (trim($page->component()) === '' || str_starts_with($page->component(), 'Halogen/')) {
            $this->problems[] = "{$at}::component() names [{$page->component()}]. Give the name that the host registers its component under, outside `Halogen/`.";
        } else {
            $this->drawn[] = ["{$at}::component()", $page->component(), true, []];
        }
        foreach ($page->handlers() as $name => $handler) {
            if (preg_match('/^[a-z0-9]+(?:-[a-z0-9]+)*$/D', (string) $name) !== 1 || $name === 'actions') {
                $this->problems[] = "{$at}::handlers(): [{$name}] is no place under the page: name it in kebab case, and not `actions`.";
            }
            if (! method_exists($handler, '__invoke')) {
                $this->problems[] = "{$at}::handlers(): {$handler} has no __invoke().";
            }
        }
    }

    /** @param Dashboard<*> $page */
    private function dashboard(PageResource $resource, Dashboard $page): void
    {
        $at = $page::class;
        try {
            $form = $page->resolveFilters();
            $widgets = WidgetProps::placed($page->widgets());
            $columns = $page->columns();
            $counts = is_int($columns) ? ['default' => $columns] : Responsive::counts($columns)->entries;
        } catch (InvalidArgumentException|LogicException|TypeError $error) {
            $this->problems[] = "{$at}: {$error->getMessage()}";

            return;
        }
        if (array_any($counts, fn (int $count): bool => $count < 1 || $count > 255)) {
            $this->problems[] = "{$at}::columns() has a grid of ".implode(', ', $counts).' columns: give 1 to 255.';
        }
        $own = "{$at}::filtersForm()";
        $this->form($own, $resource, $form, isPage: false, isModal: true);
        foreach ($form->fields as $field) {
            $this->input($resource, "{$own}: ".class_basename($field)." [{$field->name()}]", $page->filters(), $form->fields, $field);
            if ($field->afterStateUpdated !== null) {
                $this->problems[] = "{$own}: [{$field->name()}] runs afterStateUpdated(), and filters are in the page's URL alone.";
            }
            if ($field instanceof FileUpload) {
                $this->problems[] = "{$own}: [{$field->name()}] uploads a file, and filters are in the page's URL alone.";
            }
        }
        $problems = InputClass::problems($page->filters(), $form->fields);
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$own}: {$problem}", $problems));
        if ($problems === []) {
            try {
                InputClass::make($page->filters(), DashboardFilters::defaults($form->fields));
            } catch (LogicException) {
                $this->problems[] = "{$own}: {$page->filters()} takes a value that its field has no default for, and the page opens without one. Let it be null, or give it a default.";
            }
        }
        $this->widgets("{$at}::widgets()", [...$widgets, ...$resource->panelWidgets()], null);
        $this->placedAnywhere("{$at}::widgets()", $widgets);
        $added = array_map(fn (Placement $placed): string => $placed->widget, $resource->added);
        foreach (array_diff($page->withoutPanelWidgets(), $added) as $unknown) {
            $this->problems[] = "{$at}::withoutPanelWidgets() leaves out ".class_basename($unknown).", which the panel's widgets() don't add to this page.";
        }
    }

    /** @param Page<*> $page */
    private function pageWidgets(PageResource $resource, Page $page, bool $takesRecord): void
    {
        $at = $resource->declaredClass();
        try {
            $widgets = WidgetProps::placed([...$page->headerWidgets(), ...$page->footerWidgets()]);
        } catch (InvalidArgumentException $error) {
            $this->problems[] = "{$at}: {$error->getMessage()}";

            return;
        }
        $this->widgets($at, $widgets, $takesRecord ? $resource->parentResource()?->model() : null, isOfRecord: $takesRecord);
        $this->placedAnywhere($at, $widgets);
    }

    /** @param list<Placement<*>> $widgets */
    private function placedAnywhere(string $at, array $widgets): void
    {
        foreach ($widgets as $widget) {
            if ($widget->pages !== Placement::ALL) {
                $this->problems[] = "{$at}: ".class_basename($widget->widget).' is placed with on(), which is for the pages of a resource.';
            }
        }
    }

    /** @param Page<*> $page */
    private function pageTable(PageResource $resource, Page $page): void
    {
        try {
            $source = $resource->source();
            $problems = $source?->problems() ?? [];
        } catch (TypeError|BindingResolutionException $error) {
            $this->problems[] = $page::class."::table(): {$error->getMessage()}";

            return;
        }
        if ($source === null) {
            return;
        }
        array_push($this->problems, ...array_map(fn (string $problem): string => $source->source::class.": {$problem}", $problems));
        // The rows have no table whose columns to check.
        [$readsTables, $this->readsTables] = [$this->readsTables, false];
        $this->each($source, 'table', fn (): array => [...($table = $source->resolveTable())->columns, ...$table->filters]);
        $this->list($source);
        $this->readsTables = $readsTables;
    }

    /** @param Page<*> $page */
    private function formPage(PageResource $resource, Page $page): void
    {
        $at = $resource->declaredClass().'::form()';
        $takesRecord = $page instanceof OfRecord;
        /** @var class-string<Input> $data */
        $data = $page->data();
        try {
            $form = $page->resolveForm();
        } catch (TypeError $error) {
            $this->problems[] = "{$at}: {$error->getMessage()}";

            return;
        }
        $this->pageWidgets($resource, $page, $takesRecord);
        $this->pageTable($resource, $page);
        $isSaved = $page instanceof FormPage;
        if ($page instanceof FormPage && $page->submitAbility() !== null) {
            $this->ability($resource->declaredClass().'::submitAbility()', self::gated($resource), $page->submitAbility(), takesRecord: $takesRecord);
        }
        $this->form($at, $resource, $form, isPage: $isSaved, isModal: true);
        foreach ($form->fields as $field) {
            $this->input($resource, "{$at}: ".self::kindOf($field)." [{$field->name()}]", $data, $form->fields, $field);
            if (! $isSaved && $field->afterStateUpdated !== null) {
                $this->problems[] = "{$at}: [{$field->name()}] runs afterStateUpdated(), and the page saves nothing. Extend FormPage.";
            }
            if ($isSaved && $takesRecord && $field->afterStateUpdated !== null) {
                $this->problems[] = "{$at}: [{$field->name()}] runs afterStateUpdated(), which a record's page has no place for. Work it out in submit(), or use an expression.";
            }
            if (! $isSaved && $field instanceof FileUpload) {
                $this->problems[] = "{$at}: [{$field->name()}] uploads a file, and the page saves nothing. Extend FormPage.";
            }
            if ($isSaved && $field->name() === 'version') {
                $this->problems[] = "{$at}: a page's form keeps [version] for what version() answers. Name the field otherwise.";
            }
        }
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", InputClass::problems($data, $form->fields, isMounted: (new ReflectionMethod($page, 'mount'))->class !== Page::class)));
    }

    /**
     * The model whose policy holds the abilities that the resource's parts ask for.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return class-string<Model>
     */
    private static function gated(Resource $resource): string
    {
        $resource = $resource instanceof SourceResource ? $resource->page : $resource;

        return $resource instanceof PageResource ? $resource->abilityModel() ?? NoRecord::class : $resource->model();
    }

    /**
     * @param  array<string>  $names
     * @return list<string>
     */
    private static function twice(array $names): array
    {
        return array_values(array_unique(array_diff_key($names, array_unique($names))));
    }

    private function filesDisk(string $disk, bool $allowsPublic): void
    {
        $storage = (new FileStorage)->onDisk($disk);
        if (! $this->hasUploads) {
            return;
        }
        if ($storage->problem() !== null) {
            $this->problems[] = "The panel's filesDisk() [{$disk}], where an upload waits for its save, {$storage->problem()}";
        } elseif ($storage->isPublic() && ! $allowsPublic) {
            $this->problems[] = "The panel's uploads wait on [{$disk}], a public disk, where anyone reads them. Name a private one with `filesDisk()`.";
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function upload(string $at, Resource $resource, Field|Column|Filter $item): void
    {
        foreach ($item instanceof Field ? FormTree::declared([$item]) : [] as $field) {
            if (! $field instanceof TakesUploads || ! $field->takesFiles()) {
                continue;
            }
            $isOfPage = $resource instanceof PageResource;
            // A page keeps the path of an upload in its data, and its item or its text has none that it could serve.
            $isTaken = ! ($resource instanceof ManagedResource && ! $resource->isNested()) && ! $resource instanceof AccountResource && (! $isOfPage || $field === $item && $field instanceof FileUpload);
            $this->hasUploads = $this->hasUploads || $isTaken;
            if ($isTaken || $field instanceof RichEditor && ! $field->offers(RichEditorTool::AttachFiles)) {
                continue;
            }
            $of = $field === $item ? $at : "{$at}: ".self::kindOf($field)." [{$field->name()}]";
            $this->problems[] = match (true) {
                $resource instanceof AccountResource => "{$of} uploads a file, which only a user who logged in can.",
                $field instanceof FileUpload && $isOfPage => "{$of} uploads a file, which an item of a page's form doesn't take. Put the field beside the list.",
                $isOfPage => "{$of} attaches images, which a page has no record to keep for. Leave the attachFiles tool out of its toolbarButtons().",
                $field instanceof FileUpload || $field->related !== null => "{$of} uploads files, which a relation manager doesn't take. Upload them on the related resource's own page.",
                default => "{$of} attaches images, which a relation manager doesn't take. Leave the attachFiles tool out of its toolbarButtons().",
            };
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private static function at(Resource $resource): string
    {
        return match (true) {
            $resource instanceof ManagedResource => $resource->registered->declaredClass(),
            $resource instanceof SourceResource => $resource->source::class,
            $resource->lens() !== null => $resource::class."'s {$resource->lens()->name} lens",
            default => $resource::class,
        };
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function policy(Resource $resource): void
    {
        $policy = $this->gate->getPolicyFor($resource->model());
        if (! is_object($policy)) {
            $this->problems[] = self::at($resource).": {$resource->model()} has no policy, so the panel lets nobody reach it.";

            return;
        }
        // Laravel denies what a policy leaves out, without asking its `before()`.
        $store = $resource->recordStore();
        $asked = [
            'viewAny',
            ...($resource->hasCreatePage() ? ['create'] : []),
            // A policy without `view` lets the users view what they may update.
            ...($resource->hasEditPage() || ! is_callable([$policy, 'view']) ? ['update'] : []),
            ...($store === null || $store instanceof DeletesRecords ? ['delete'] : []),
        ];
        $missing = array_filter($asked, fn (string $ability): bool => ! is_callable([$policy, $ability]));
        if ($missing !== []) {
            $this->problems[] = self::at($resource).': '.$policy::class.' lacks '.implode(', ', array_map(fn (string $ability): string => "{$ability}()", $missing)).'.';
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function tenant(Resource $resource): void
    {
        $at = self::at($resource);
        try {
            $owner = $resource->resolveTenantOwnershipRelationship()?->name();
            if ($this->tenants !== null && $resource->isScopedToTenant() && $resource->recordStore() === null) {
                TenantOwnership::path($resource, $this->tenants, $this->resources);
            }
        } catch (LogicException|TypeError $error) {
            $this->problems[] = "{$at}: {$error->getMessage()}";

            return;
        }
        if ($this->tenants === null && $resource->namesTenant()) {
            $this->problems[] = "{$at}: its records belong to a tenant through {$owner}(), and the panel has no tenants. Name them with `tenant()`.";
        }
        if ($owner !== null && ! $resource->isScopedToTenant()) {
            $this->problems[] = "{$at}: it names what holds its tenant, {$owner}(), and shares its records between the tenants. Keep one of the two.";
        }
        // A field that chooses one of the model's records asks the first.
        $first = array_find($this->resources, fn (Resource $other): bool => $other->model() === $resource->model());
        if ($this->tenants !== null && $first !== null && $first->isScopedToTenant() !== $resource->isScopedToTenant()) {
            $this->problems[] = "{$at}: it and ".$first::class." share a model, and only one of them keeps to the tenant's records.";
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function nesting(Resource $resource): void
    {
        $parent = $resource->parentResource();
        if ($parent === null) {
            return;
        }
        $at = $resource::class;
        if ($resource->isSimple()) {
            $this->problems[] = "{$at}: a nested resource has pages of its own, so it can't be simple.";
        }
        if ($resource->cluster() !== null) {
            $this->problems[] = "{$at}: its pages go under those of ".$parent::class.", so it can't join the cluster {$resource->cluster()} too.";
        }
        $this->recordSegment($at, $parent, $resource->slug());
    }

    /**
     * Refuses a place under a record that another of its pages has.
     *
     * @param  \Halogen\Resource<Model>  $resource  The record's.
     */
    private function recordSegment(string $at, Resource $resource, string $slug): void
    {
        $taken = [
            ...array_fill_keys(self::RECORD_SEGMENTS, 'the panel'),
            ...array_map(fn (RegisteredManager $one): string => $one->manager::class, array_column(array_map(fn (RegisteredManager $one): array => [$one->slug(), $one], $this->managers->pages($resource)), 1, 0)),
        ];
        if (isset($taken[$slug])) {
            $this->problems[] = "{$at} has the slug [{$slug}], which {$taken[$slug]} has under a record of ".$resource::class.'. Give it a `slug()` of its own.';
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function version(Resource $resource): void
    {
        $column = $resource->resolveVersion();
        if ($column === null) {
            return;
        }
        $at = self::at($resource)."::version(): [{$column->name()}]";
        if (! $resource->hasVersionCheck()) {
            $this->problems[] = "{$at} counts the saves, which hasVersionCheck() doesn't check. Remove one of them.";
        }
        if ($column->model() !== $resource->model()) {
            $this->problems[] = "{$at} names a column of {$column->model()}, but the resource's model is {$resource->model()}.";

            return;
        }
        $this->column($at, new ($resource->model()), $column->name(), [ValueKind::Number]);
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function tenantField(string $at, Resource $resource, Field $field): void
    {
        $owner = $resource->isScopedToTenant() ? $resource->resolveTenantOwnershipRelationship()?->name() : null;
        $holder = $owner === null ? null : (new ($resource->model()))->{$owner}();
        $name = match (true) {
            $holder instanceof BelongsTo && $holder->getRelated()::class === $this->tenants => $holder->getForeignKeyName(),
            $holder instanceof BelongsToMany => $owner,
            default => null,
        };
        if ($name === $field->name()) {
            $this->problems[] = "{$at} writes the record's tenant, which the panel takes from the URL. Remove the field.";
        }
    }

    /**
     * Whether PHP could build the part at all.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Closure(): list<Field|Column|Filter>  $build
     */
    private function each(Resource $resource, string $part, Closure $build): bool
    {
        $at = self::at($resource).'::'.$part.'()';
        try {
            $items = $build();
            // The fields of an item are built as they are first read.
            self::buildItems($items);
        } catch (TypeError $error) {
            // PHP stops at a column given for a relation, so the part's other problems wait for the next run.
            $this->problems[] = "{$at}: {$error->getMessage()}";

            return false;
        }
        $names = array_map(fn (Field $field): string => $field->name(), array_filter($items, fn (Field|Column|Filter $item): bool => $item instanceof Field && $item->column->model() === $resource->model() && $this->isNamed($item)));
        foreach ($items as $item) {
            $this->item($resource, $at.': '.self::kindOf($item), $item);
            if ($item instanceof Select && array_diff($item->parentsOfOptions(), $names) !== []) {
                $this->problems[] = "{$at}: Select [{$item->name()}] finds its options from [".implode('], [', array_diff($item->parentsOfOptions(), $names)).'], which the form has no field of.';
            }
        }

        return true;
    }

    /** @param array<Field|Column|Filter|Entry> $fields */
    private static function buildItems(array $fields): void
    {
        foreach ($fields as $field) {
            foreach ($field instanceof ListField ? $field->itemForms() : [] as $form) {
                self::buildItems($form->form->fields);
            }
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  bool  $isPage  Whether it's the form of the resource's own pages, which alone run its layouts' actions.
     * @param  bool  $isModal  Whether it's an action's, which the policy's methods decide on without a record.
     * @param  bool  $isItem  Whether it's that of a list's items.
     */
    private function form(string $at, Resource $resource, Form $form, bool $isPage = false, bool $isModal = false, bool $isItem = false): void
    {
        $written = array_merge([], ...array_map(fn (Operation $operation): array => self::repeated(array_filter(
            $form->fields,
            fn (Field $field): bool => $this->isNamed($field) && $field->writesOn($operation),
        )), [Operation::Create, Operation::Edit]));
        foreach (array_unique($written) as $name) {
            $this->problems[] = "{$at}: two fields write [{$name}] on one page. Keep one, or hide one there.";
        }
        if ($isPage && $resource->hasVersionCheck() && ! $resource instanceof ResourceWithoutPages && ! $resource instanceof PageResource && array_any($form->fields, fn (Field $field): bool => $this->isNamed($field) && $field->name() === 'version')) {
            $this->problems[] = "{$at}: a save carries the version of its record in [version]. Name the field otherwise, or return false from hasVersionCheck().";
        }
        foreach ($isItem ? [] : array_filter($form->fields, fn (Field $field): bool => $field->isDistinct) as $field) {
            $this->problems[] = "{$at}: [{$field->name()}] is `distinct()` among the items of a list, and it's in none.";
        }
        if (! $isPage || $resource->isSimple() || $resource instanceof PageResource) {
            foreach (array_filter($form->fields, fn (Field $field): bool => $field instanceof RelatedRecord) as $field) {
                $this->problems[] = "{$at}: a layout edits the related record of [{$field->name()}], which only the form of a resource's own create and edit pages can. Edit it there, or in its own resource.";
            }
        }
        foreach ($resource instanceof PageResource ? $form->fields : [] as $field) {
            $settings = $field instanceof ChoosesRecords ? $field->relatedRecords()?->settings : null;
            if ($settings !== null && ($settings->createsOption || $settings->editsOption || $settings->opensTable)) {
                $this->problems[] = "{$at}: [{$field->name()}] opens a form or a table of its options, which only the form of a resource does. Drop createOptionForm(), editOptionForm() and tableSelect().";
            }
        }
        if ($form->disabledWhen !== null && ($isModal || $isItem || $resource instanceof PageResource || ! $isPage && ! $resource instanceof ManagedResource)) {
            $this->problems[] = "{$at}: disabledWhen() reads the record that a resource's own form saves, and this form saves none. Disable its fields.";
        }
        $this->colors($at, $form);
        $this->drawn($at, [...$form->fields, ...$form->layouts(), ...$form->entries()]);
        $abilities = [];
        foreach ($form->layouts() as $layout) {
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", $layout->misuses()));
            foreach (array_diff($layout->shown->abilities, $abilities) as $ability) {
                $isModal
                    ? $this->ability("{$at}: ".class_basename($layout), self::gated($resource), $ability, takesRecord: false)
                    : $this->itemAbility("{$at}: ".class_basename($layout), $resource, $ability);
                $abilities[] = $ability;
            }
        }
        if ($isItem && $form->entries() !== []) {
            $this->problems[] = "{$at}: an item of a list shows fields alone. Move its entries out.";
        } else {
            $this->formEntries($at, $resource, $form, $isModal);
        }
        $this->formActions($at, $resource, $form, $isPage);
        $cycle = self::cycle(array_filter($form->fields, $this->isNamed(...)));
        if ($cycle !== []) {
            $this->problems[] = "{$at}: the conditions that hide or disable [".implode('] and [', $cycle).'] read these fields themselves, so the form never settles which of them it submits.';
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function infolist(Resource $resource): void
    {
        $at = $resource::class.'::infolist()';
        try {
            $infolist = $resource->resolveInfolist();
            if ($infolist === null) {
                return;
            }
            $this->colors($at, $infolist);
            $this->entries($at, $resource, $infolist);
            foreach ($infolist->entries as $entry) {
                if ($entry->suffixAction !== null) {
                    $this->shownAction("{$at}: the {$entry->name()} entry", $resource, $entry->suffixAction);
                }
            }
            foreach ($infolist->layouts() as $layout) {
                array_map(fn (Item|string $action) => $this->shownAction("{$at}: ".class_basename($layout), $resource, $action), $layout->recordActions());
            }
        } catch (LogicException|TypeError|BindingResolutionException $error) {
            $this->problems[] = "{$at}: {$error->getMessage()}";
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Item|class-string<HasDefinition<*, *>>  $action
     */
    private function shownAction(string $at, Resource $resource, Item|string $action): void
    {
        if ($action instanceof SaveSectionAction || is_string($action) && is_a($action, FormAction::class, true)) {
            $this->problems[] = "{$at} shows an action that runs on a form. Name one of the record's.";

            return;
        }
        $bound = $this->actions->placed($resource, $action);
        if ($bound === null) {
            $this->problems[] = "{$at} shows ".(is_string($action) ? $action : $action::class).', which runs only where the table\'s recordActions() or viewHeaderActions() place it: add it to one of them.';
        } elseif ($bound->definition instanceof UrlAction) {
            $this->action($resource, "{$at}: [{$bound->name}]", $bound, isPlaced: true);
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  bool  $isModal  Whether an action's modal shows it, which reads the record alone.
     */
    private function entries(string $at, Resource $resource, Infolist $infolist, bool $isModal = false): void
    {
        if ($infolist->hasFields()) {
            $this->problems[] = "{$at} holds a field, which only a form fills in. Show the value with an entry.";
        }
        foreach ($infolist->layouts() as $layout) {
            $name = class_basename($layout);
            if (count($layout->actions()) !== count($layout->recordActions())) {
                $this->problems[] = "{$at}: {$name} has actions that an infolist shows nowhere. A section's headerActions() alone show there.";
            }
            if ($isModal && $layout->recordActions() !== []) {
                $this->problems[] = "{$at}: {$name} has actions, and a modal's content shows none.";
            }
            $this->shownFor("{$at}: {$name}", $resource, $layout->shown->abilities, $isModal);
        }
        $this->drawn($at, [...$infolist->entries, ...$infolist->layouts()]);
        $sources = [];
        foreach ($infolist->entries as $entry) {
            $this->entry("{$at}: ".class_basename($entry), $resource, $entry, $isModal);
            $sources[$entry->name()][] = $entry->column;
        }
        foreach ($sources as $name => $columns) {
            if (array_any($columns, fn (mixed $column): bool => $column != $columns[0] || $column instanceof Computed && count($columns) > 1)) {
                $this->problems[] = "{$at}: two entries give [{$name}] values of their own. Name one of them otherwise.";
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function entry(string $at, Resource $resource, Entry $entry, bool $isModal): void
    {
        $at .= " [{$entry->name()}]";
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", $entry->problems()));
        $this->shownFor($at, $resource, $entry->shown->abilities, $isModal);
        $source = $entry->column;
        if ($isModal && ($entry->shown->lazy !== null || $entry->suffixAction !== null || $source instanceof Aggregate || $source instanceof RelatedTrend || $source instanceof RelatedColumn || $source instanceof Relation)) {
            $this->problems[] = "{$at} shows in a modal, which reads the record's own columns at once: leave out relations, aggregates, actions and lazy() sections.";

            return;
        }
        if (! $source instanceof Computed && $source->model() !== $resource->model()) {
            $this->problems[] = "{$at} names a column of {$source->model()}, but the resource's model is {$resource->model()}.";

            return;
        }
        match (true) {
            $source instanceof Computed => null,
            $source instanceof Aggregate => $this->aggregate($at, $entry, $source),
            $source instanceof RelatedTrend => $this->trend($at, $source),
            $source instanceof Relation => null,
            $source instanceof ModelColumn => $this->column($at, $source->holder(), $source->name(), $entry->accepts()),
            default => ($holder = $this->related($at, $source)) === null ? null : $this->column($at, $holder, $source->name(), $entry->accepts()),
        };
        if ($entry instanceof ProgressEntry && $entry->maximum instanceof ModelColumn) {
            $this->maximum("{$at}: max()", $resource->model(), $entry->maximum);
        }
        if ($entry instanceof TextEntry) {
            $this->peek($at, $entry->column, $entry->peeks, $entry->peeked);
        }
        if ($entry instanceof FileEntry && $entry->names !== null) {
            $this->column("{$at}: fileNames()", $entry->names->holder(), $entry->names->name(), [ValueKind::Text, ValueKind::Json]);
        }
        if ($entry instanceof RepeatableEntry && $entry->item !== null) {
            $this->itemEntries($at, $entry, $entry->item);
        }
    }

    /**
     * @param  class-string<Model>  $model
     * @param  ModelColumn<*, mixed>  $column
     */
    private function maximum(string $at, string $model, ModelColumn $column): void
    {
        if ($column->model() !== $model) {
            $this->problems[] = "{$at} names a column of {$column->model()}, and the bar shows one of {$model}.";
        } else {
            $this->column($at, $column->holder(), $column->name(), [ValueKind::Number]);
        }
    }

    private function trend(string $at, RelatedTrend $trend): bool
    {
        $holder = $this->related($at, $trend->date);
        if ($holder === null) {
            return false;
        }
        if (! $trend->isReadable()) {
            $this->problems[] = "{$at} draws a HasMany, a MorphMany or a relation through a join table, and {$trend->date->relation()}() is a ".class_basename((string) $trend->date->relationType()).'.';
        }
        $value = $trend->value;
        if ($value !== null && ($value->model() !== $trend->model() || $value->relation() !== $trend->date->relation())) {
            $this->problems[] = "{$at} draws {$trend->date->relation()}() over time and adds up {$value->relation()}(). Name a column of the first.";

            return true;
        }
        foreach (array_filter([[$trend->date, ValueKind::Date], $value === null ? null : [$value, ValueKind::Number]]) as [$column, $kind]) {
            $this->column($at, $holder, $column->name(), [$kind]);
            if (in_array($column->name(), $holder->getHidden(), true)) {
                $this->problems[] = "{$at} would tell what ".$holder::class.' hides.';
            }
        }
        if (ValueKind::ofCast((string) ModelCast::of($holder, $trend->date->name())) !== ValueKind::Date) {
            $this->problems[] = "{$at} draws [{$trend->date->name()}] over time, which needs a cast to a date or a datetime.";
        }

        return true;
    }

    /** @param list<string> $entries */
    private function peek(string $at, mixed $column, bool $peeks, array $entries): void
    {
        if (! $peeks || ! $column instanceof RelatedColumn || $column->relationType() === null) {
            return;
        }
        $model = $column->holder()::class;
        $resource = $this->resourceOf($model);
        $infolist = $resource === null || $resource->parentResource() !== null ? null : $resource->resolveInfolist();
        if ($resource === null || $infolist === null) {
            $this->problems[] = "{$at} peeks at a {$model}, and the panel has no resource of it with an infolist, or only one nested under a parent. Give the model's resource an infolist().";

            return;
        }
        foreach ($entries as $name) {
            if (! array_any($infolist->entries, fn (Entry $entry): bool => $entry->name() === $name)) {
                $this->problems[] = "{$at} peeks at [{$name}], and ".$resource::class.'::infolist() has no such entry.';
            }
        }
    }

    /** @param class-string<Model|Input> $item */
    private function itemEntries(string $at, RepeatableEntry $entry, string $item): void
    {
        $source = $entry->column;
        $related = $source instanceof Relation ? (new ($source->model()))->{$source->name()}() : null;
        if ($related instanceof MorphTo || $related instanceof EloquentRelation && $related->getRelated()::class !== $item) {
            $this->problems[] = "{$at} repeats the records of {$entry->name()}(), and its schema() shows {$item}.";
        } elseif ($related === null && ! is_a($item, Input::class, true)) {
            $this->problems[] = "{$at} repeats the items of a list, and its schema() shows {$item}, which isn't an Input.";
        }
        $this->drawn($at, $entry->entries());
        foreach ($entry->entries() as $child) {
            $column = $child->column;
            if (! $column instanceof ModelColumn) {
                continue;
            }
            $place = "{$at}: ".class_basename($child)." [{$child->name()}]";
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$place} {$problem}", $child->problems()));
            if ($child instanceof ProgressEntry && $child->maximum instanceof ModelColumn && is_a($item, Model::class, true)) {
                $this->maximum("{$place}: max()", $item, $child->maximum);
            }
            if ($child instanceof TextEntry && $child->peeks) {
                $this->problems[] = "{$place} peeks at a related record, which an item shows none of.";
            }
            if ($column->model() !== $item) {
                $this->problems[] = "{$place} names a column of {$column->model()}, and the items are {$item}.";
            } elseif (is_a($item, Model::class, true)) {
                $this->column($place, new $item, $column->name(), $child->accepts());
            } else {
                $cast = $column->cast();
                $kind = $cast === null ? null : ValueKind::ofCast($cast);
                if ($kind !== null && ! in_array($kind, $child->accepts(), true)) {
                    $this->problems[] = "{$place} takes ".implode(' or ', array_column($child->accepts(), 'value')).", and the item holds {$kind->value}.";
                }
            }
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $abilities
     */
    private function shownFor(string $at, Resource $resource, array $abilities, bool $isModal): void
    {
        foreach (array_unique($abilities) as $ability) {
            $isModal ? $this->ability($at, self::gated($resource), $ability, takesRecord: false) : $this->itemAbility($at, $resource, $ability);
        }
    }

    /**
     * The entries among a form's fields, which show the record's own columns.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function formEntries(string $at, Resource $resource, Form $form, bool $isModal): void
    {
        $shown = array_merge(array_map(fn (Entry $entry): Shown => $entry->shown, $form->entries()), array_map(fn (Layout $layout): Shown => $layout->shown, $form->layouts()));
        if (array_any($shown, fn (Shown $one): bool => $one->conditions !== [] || $one->lazy !== null)) {
            $this->problems[] = "{$at} has visibleUsing() or lazy(), which read the record of an infolist. A form takes visibleWhen().";
        }
        foreach ($form->entries() as $entry) {
            $name = class_basename($entry)." [{$entry->name()}]";
            $isPrivate = ($entry instanceof FileEntry || $entry instanceof ImageEntry || $entry instanceof TextEntry) && $entry->storage()?->isPublic() === false;
            if ($isPrivate && $resource instanceof PageResource) {
                $this->problems[] = "{$at}: {$name} shows files of a private disk, whose links go to those who may view the record that holds them. A page has none.";
            }
            if ($resource instanceof PageResource) {
                if ($entry->suffixAction !== null || ! $entry->column instanceof Computed && ! ($entry->column instanceof ModelColumn && $entry->column->isOfAction())) {
                    $this->problems[] = "{$at}: {$name} shows what the page's data doesn't hold. Take its column from the closure's argument, or compute it.";
                }
            } elseif ($isModal) {
                $this->problems[] = "{$at}: {$name} shows the record among an action's fields: move it to the modal's content().";
            } elseif ($entry->suffixAction !== null || $entry->column instanceof RelatedColumn || $entry->column instanceof Relation || $entry->column instanceof Aggregate || $entry->column instanceof RelatedTrend) {
                $this->problems[] = "{$at}: {$name} shows a relation, an aggregate or an action, which an infolist's entry alone does.";
            } else {
                $this->entry("{$at}: ".class_basename($entry), $resource, $entry, isModal: false);
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function formActions(string $at, Resource $resource, Form $form, bool $isPage): void
    {
        $items = array_merge([], ...array_map(fn (Field|Layout $part): array => $part->actions(), [...$form->fields, ...$form->layouts()]));
        // The browser alone runs a client action, which the modal of a simple resource's list shows too.
        if ($isPage && $resource->isSimple() && ! $resource instanceof PageResource) {
            $items = array_values(array_filter($items, fn (Item|string $item): bool => ! $item instanceof ClientAction));
            $isPage = false;
        }
        if ($items === []) {
            return;
        }
        if ($resource instanceof PageResource && $resource->page instanceof OfRecord) {
            $this->problems[] = "{$at}: a record's page runs no action of its form. Place it on the resource's form, or in the header of its edit page.";

            return;
        }
        if (! $isPage) {
            $this->problems[] = "{$at}: only the form of a resource's create and edit pages, and that of a FormPage, runs actions on what it holds. Remove them.";

            return;
        }
        try {
            $actions = $this->actions->inLayout($resource, $items)->all();
        } catch (LogicException|TypeError|BindingResolutionException $error) {
            $this->problems[] = "{$at}: {$error->getMessage()}";

            return;
        }
        $names = array_map(fn (BoundAction $action): string => $action->name, $actions);
        foreach ($actions as $action) {
            $this->action($resource, "{$at}: [{$action->name}]", $action, $action->kind === ActionKind::Form);
        }
        foreach (array_unique(array_diff_key($names, array_unique($names))) as $name) {
            $this->problems[] = "{$at}: two actions are [{$name}]. Give one a name() of its own.";
        }
    }

    /**
     * Fields whose conditions read one another in a circle, or none. A layout's conditions are its fields' too.
     *
     * @param  array<Field>  $fields
     * @return list<string>
     */
    private static function cycle(array $fields): array
    {
        $reads = [];
        foreach ($fields as $field) {
            $base = $field->base();
            $conditions = array_filter([$base->visibleWhen, $base->hiddenWhen, $base->disabledWhen], fn (mixed $condition): bool => $condition instanceof Expr);
            $reads[$field->name()] = array_merge($reads[$field->name()] ?? [], ...array_map(Condition::fields(...), array_values($conditions)));
        }
        // Those that read none of the rest, or that none of the rest reads, are in no circle.
        do {
            $before = count($reads);
            $read = array_merge([], ...array_values($reads));
            $reads = array_filter($reads, fn (array $names, int|string $name): bool => array_intersect_key(array_flip($names), $reads) !== [] && in_array((string) $name, $read, true), ARRAY_FILTER_USE_BOTH);
        } while (count($reads) < $before);

        return array_map(strval(...), array_keys($reads));
    }

    /**
     * @param  array<Field>  $fields
     * @return list<string>
     */
    private static function repeated(array $fields): array
    {
        $names = array_map(fn (Field $field): string => $field->name(), $fields);

        return array_values(array_unique(array_diff_key($names, array_unique($names))));
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function list(Resource $resource): void
    {
        try {
            $table = $resource->resolveTable();
        } catch (TypeError) {
            return;
        }
        $at = self::at($resource).'::table()';
        $this->colors($at, $table);
        $names = array_map(fn (Filter $filter): string => $filter->name, $table->filters);
        foreach (array_unique(array_diff_key($names, array_unique($names))) as $name) {
            $this->problems[] = "{$at}: two filters are [{$name}]. Give one a name() of its own.";
        }
        $names = array_map(fn (Column $column): string => $column->name(), $table->columns);
        foreach (array_unique(array_diff_key($names, array_unique($names))) as $name) {
            $this->problems[] = "{$at}: two columns are [{$name}].";
        }
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", $table->problems()));
        if ($table->expansion !== null) {
            $this->entries("{$at}: expand()", $resource, $table->expansion, isModal: true);
        }
        if ($table->emptyState !== null) {
            $this->drawn[] = [$at, $table->emptyState->component, false, $table->emptyStateProps];
        }
        if ($table->readOnlyAbility !== null) {
            $this->itemAbility("{$at}: readOnlyFor()", $resource, $table->readOnlyAbility);
        }
        if (! $resource->hasTrash() && array_any($table->filters, fn (Filter $filter): bool => $filter instanceof TrashedFilter)) {
            $this->problems[] = "{$at}: TrashedFilter ".$this->withoutTrash($resource);
        }
        foreach ($table->defaultSort as $level) {
            if ($level->column === null) {
                if ($table->pagination->isByCursor()) {
                    $this->problems[] = "{$at}: defaultSort() [{$level->name}] can't order a list that pages by cursor, which orders by its columns.";
                } elseif (in_array($level->name, $names, true)) {
                    $this->problems[] = "{$at}: defaultSort() [{$level->name}] has the name of a column.";
                }
            } elseif (! $level->column instanceof Aggregate) {
                $this->named($resource, "{$at}: defaultSort()", $level->column);
            } elseif (! array_any($table->columns, fn (Column $column): bool => $column->column instanceof Aggregate && $column->name() === $level->column->name())) {
                $this->problems[] = "{$at}: defaultSort() counts [{$level->column->relation()}], which no column of the list shows. Add a TextColumn::count().";
            }
        }
        foreach ($table->filters as $filter) {
            $this->fieldsFilter($resource, "{$at}: ".class_basename($filter)." [{$filter->name}]", $filter);
        }
        foreach ($table->searchable as $column) {
            $this->named($resource, "{$at}: searchable()", $column, isSearched: true);
        }
        if ($table->searchMode === SearchMode::FullText) {
            $this->fullText($at, $resource, $table);
        }
        foreach ($table->groups as $group) {
            $name = "{$at}: the group [{$group->name()}]";
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$name} {$problem}.", $group->problems()));
            $this->named($resource, $name, $group->column);
            if ($table->pagination->isByCursor() && ($group->column instanceof RelatedColumn || $group->values() !== null || $this->isNullable($group->column->holder(), $group->column->name()))) {
                $this->problems[] = "{$name} can't order a list that pages by cursor, which orders by its own columns that never hold null, without labels().";
            }
        }
        foreach ($table->tabs as $tab) {
            foreach ($tab->filters as [$column]) {
                $this->named($resource, "{$at}: the tab [{$tab->name}]", $column);
            }
        }
        if ($table->pagination->isByCursor()) {
            $this->cursor($at, $resource, $table);
        }
        foreach ($table->liveEvents as [$event, $channel]) {
            $this->liveEvent("{$at}: liveOnChannel()", $event, $channel);
        }
        $this->writes($at, $resource, $table);
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function fullText(string $at, Resource $resource, Table $table): void
    {
        $indexed = ListSearch::indexed([...array_merge(...array_map(fn (Column $column): array => $column->isInListSearch ? $column->searchColumns() : [], $table->columns)), ...$table->searchable]);
        if ($indexed === []) {
            $this->problems[] = "{$at}: searchMode(SearchMode::FullText) has no index to read. Make a text column searchable.";
        }
        $model = new ($resource->model());
        if (! Dialect::losesNulls($model)) {
            return;
        }
        if ($table->searchVector !== null) {
            $this->named($resource, "{$at}: searchVector()", $table->searchVector);

            return;
        }
        $nullable = array_filter($indexed, fn (string $name): bool => $this->isNullable($model, $name));
        if ($nullable !== []) {
            $this->problems[] = "{$at}: a full-text search never finds a record whose [".implode(', ', $nullable).'] is null. Give the column a default, or keep the words in a searchVector().';
        }
    }

    /**
     * What the list itself writes, each through the form's field of its column.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function writes(string $at, Resource $resource, Table $table): void
    {
        $written = [];
        foreach ($table->columns as $column) {
            if ($column instanceof EditableColumn && $column->column instanceof ModelColumn) {
                $written[] = [class_basename($column), $column->name(), $column instanceof SelectColumn && $column->relation() !== null];
            }
        }
        if ($table->board !== null) {
            $written[] = ['the board', $table->board->column->name(), $table->board->title !== null];
            $this->named($resource, "{$at}: the board", $table->board->column);
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$at}: the board {$problem}", $table->board->problems()));
        }
        foreach ($table->calendar?->columns() ?? [] as $column) {
            $this->named($resource, "{$at}: the calendar", $column);
        }
        foreach ($table->calendar?->moved() ?? [] as $column) {
            $written[] = ['the calendar', $column->name(), false];
        }
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$at}: the calendar {$problem}.", $table->calendar?->problems() ?? []));
        if ($table->position !== null) {
            $this->named($resource, "{$at}: reorderable()", $table->position);
            $this->ability("{$at}: reorderable()", $resource->model(), 'reorder', false);
            if ($resource->lens() !== null) {
                $this->problems[] = "{$at}: reorderable() needs every record of the resource, and a lens has some of them. Reorder them in the resource's own table.";
            }
        }
        if ($resource instanceof ManagedResource) {
            if (! $resource->isNested() && ($written !== [] || $table->position !== null)) {
                $this->problems[] = "{$at}: a relation manager has no cell that writes, no board, no calendar and no order of its own. Edit its records with an action.";
            }

            return;
        }
        foreach ($written as [$what, $name, $choosesRecords]) {
            $field = array_find($resource->resolveForm()->fields, fn (Field $field): bool => $field->name() === $name && $field->writesOn(Operation::Edit));
            if ($field === null) {
                $this->problems[] = "{$at}: {$what} writes [{$name}] through the form's field of that column, which the form needs on the edit page.";
            } elseif ($choosesRecords && ! ($field instanceof ChoosesRecords && $field->relatedRecords() !== null)) {
                $this->problems[] = "{$at}: {$what} chooses a related record for [{$name}], and the form's field doesn't.";
            }
        }
    }

    private function liveEvent(string $at, string $event, string $channel): void
    {
        if (! is_a($event, ShouldBroadcast::class, true)) {
            $this->problems[] = "{$at} follows [{$event}], which isn't an event that broadcasts. Implement ".ShouldBroadcast::class.' on it.';

            return;
        }
        try {
            (new LiveProp(null, $event, $channel))->liveListeners();
        } catch (LogicException $error) {
            $this->problems[] = "{$at}: {$error->getMessage()}";
        }
        $problem = Channels::problem($channel, $this->tenants !== null);
        if ($problem !== null) {
            $this->problems[] = "{$at}: {$problem}";
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function transfers(Resource $resource): void
    {
        $at = self::at($resource).'::globalSearch()';
        try {
            foreach ($resource->resolveGlobalSearch()->columns ?? [] as $column) {
                $this->named($resource, $at, $column, isSearched: true);
            }
        } catch (LogicException|TypeError $error) {
            $this->problems[] = "{$at}: {$error->getMessage()}";
        }
        foreach (['export' => $resource->resolveExporter(...), 'import' => $resource->resolveImporter(...)] as $transfer => $resolve) {
            $at = self::at($resource)."::{$transfer}()";
            try {
                $declared = $resolve();
            } catch (LogicException|TypeError $error) {
                $this->problems[] = "{$at}: {$error->getMessage()}";

                continue;
            }
            if ($declared instanceof Exporter) {
                $this->exporter($at, $resource, $declared);
            } elseif ($declared instanceof Importer) {
                $this->importer($at, $resource, $declared);
            }
            if ($declared?->options !== null) {
                $this->action($resource, "{$at}: options()", $declared->options, isPlaced: true);
                foreach ($declared->options->fields as $field) {
                    if ($field instanceof FileUpload || RecordForm::isCurrentPassword($field)) {
                        $this->problems[] = "{$at}: options() asks for [{$field->name()}], and a queue keeps neither a file nor a password.";
                    }
                }
            }
        }
    }

    /** @param Resource<*> $resource */
    private function exporter(string $at, Resource $resource, Exporter $exporter): void
    {
        foreach (self::twice(array_map(fn (Format $format): string => $format->id(), $exporter->formats)) as $id) {
            $this->problems[] = "{$at}: two formats are [{$id}].";
        }
        foreach ($exporter->formats as $format) {
            if (preg_match('/^[a-z0-9]+$/D', $format->extension()) !== 1) {
                $this->problems[] = "{$at}: the format [{$format->id()}] has the extension [{$format->extension()}]. Give lower case letters and digits, without a dot.";
            }
            if ($format->label() === null && ! in_array($format->id(), ['csv', 'xlsx'], true)) {
                $this->problems[] = "{$at}: the format [{$format->id()}] has no label().";
            }
        }
        $workbooks = app(OpenSpout::class)->problem();
        if ($workbooks !== null && array_any($exporter->formats, fn (Format $format): bool => $format instanceof Xlsx)) {
            $this->problems[] = "{$at}: {$workbooks}";
        }
        foreach (self::twice(array_map(fn (ExportColumn $column): string => $column->name(), $exporter->columns)) as $name) {
            $this->problems[] = "{$at}: two columns are [{$name}].";
        }
        foreach ($exporter->columns as $column) {
            $this->exportColumn("{$at}: [{$column->name()}]", $resource, $column->column);
        }
    }

    /**
     * @param  Resource<*>  $resource
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Computed  $column
     */
    private function exportColumn(string $at, Resource $resource, ModelColumn|RelatedColumn|Aggregate|Computed $column): void
    {
        if ($column instanceof Computed || $resource instanceof ManagedResource && ManagedResource::isOfJoinRow($column)) {
            return;
        }
        if ($column->model() !== $resource->model()) {
            $this->problems[] = "{$at} names a column of {$column->model()}, but the resource's model is {$resource->model()}.";

            return;
        }
        if ($column instanceof Aggregate) {
            $this->aggregate($at, TextColumn::computed('value', fn (): string => ''), $column);

            return;
        }
        $holder = $column instanceof RelatedColumn ? $this->related($at, $column) : $column->holder();
        if ($holder !== null) {
            $this->column($at, $holder, $column->name(), ValueKind::cases());
            if (in_array($column->name(), $holder->getHidden(), true)) {
                $this->problems[] = "{$at} would tell what ".$holder::class.' hides.';
            }
        }
    }

    /** @param Resource<*> $resource */
    private function importer(string $at, Resource $resource, Importer $importer): void
    {
        $names = [];
        foreach ($importer->columns as $column) {
            $source = $column->column;
            $name = $source instanceof RelatedColumn ? "{$source->relation()}.{$source->name()}" : $source->name();
            if ($source->model() !== $resource->model()) {
                $this->problems[] = "{$at}: [{$name}] names a column of {$source->model()}, but the resource's model is {$resource->model()}.";

                continue;
            }
            if ($source instanceof RelatedColumn && Imports::name($column) === null) {
                $this->problems[] = "{$at}: [{$name}] relates through {$source->relation()}(), whose key another table holds. Import a BelongsTo.";

                continue;
            }
            $names[] = (string) Imports::name($column);
            $field = Imports::field($resource, $column);
            if ($field === null) {
                $this->problems[] = "{$at}: [{$name}] is no field that the form writes, which an import writes through.";
            } elseif ($field instanceof FileUpload) {
                $this->problems[] = "{$at}: [{$name}] is a field of files, which no cell holds.";
            } elseif ($field->related !== null && ! $field->related instanceof ImportsValue) {
                $this->problems[] = "{$at}: [{$name}] keeps its value in a table of its own, and ".$field->related::class.' reads none from a cell: implement ImportsValue.';
            } elseif ($source instanceof RelatedColumn && ! ($field instanceof ChoosesRecords && $field->relatedRecords() !== null)) {
                $this->problems[] = "{$at}: [{$name}] finds a record by its title, and the form's field offers none. Make it a Select::relationship().";
            }
            if ($column->fallback !== null && ! $source instanceof RelatedColumn) {
                $this->problems[] = "{$at}: [{$name}] has a fallback(), which only a relationship's column takes.";
            }
        }
        foreach (self::twice($names) as $name) {
            $this->problems[] = "{$at}: two columns are [{$name}].";
        }
        if ($names === []) {
            $this->problems[] = "{$at} has no columns.";
        }
        $resolve = $importer->resolve?->name();
        if ($resolve !== null && ! in_array($resolve, $names, true)) {
            $this->problems[] = "{$at}: resolveRecord() finds records by [{$resolve}], which the import has no column of.";
        }
        if ($importer->resolve?->isInput === true) {
            $this->problems[] = "{$at}: resolveRecord() finds records by [{$resolve}], which is no column of theirs.";
        }
        if ($resolve === null && $importer->isUpdateOnly) {
            $this->problems[] = "{$at}: updateOnly() needs resolveRecord(), which finds the records.";
        }
        if ($resource instanceof ManagedResource && ! $importer->isUpdateOnly && ! array_any($resource->indexHeaderActions(), fn (mixed $action): bool => $action instanceof CreateAction)) {
            $this->problems[] = "{$at} creates records, which this manager doesn't offer: add CreateAction to headerActions(), or updateOnly().";
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function subNavigation(Resource $resource): void
    {
        $at = self::at($resource).'::recordSubNavigation()';
        foreach ($resource->recordSubNavigation() as $page) {
            $nested = $page->nested === null ? null : $this->resources[$page->nested] ?? null;
            if ($page->nested !== null && ($nested === null || $nested->parentResource() !== $resource)) {
                $this->problems[] = "{$at}: {$page->nested} isn't nested under this resource. Name the relation with `parentRelationship()`, and register both.";
            }
        }
        foreach ($resource->recordSubNavigation() as $page) {
            if ($page->own !== null && ($resource->isSimple() || $resource->parentResource() !== null)) {
                $this->problems[] = "{$at}: {$page->own} is a page of a record, which a ".($resource->isSimple() ? 'simple' : 'nested').' resource has no place for.';
            }
        }
        $pages = array_map(fn (SubNavigationPage $page): string => $page->own ?? $page->manager ?? $page->nested ?? (string) $page->page?->name, $resource->recordSubNavigation());
        foreach (array_unique(array_diff_key($pages, array_unique($pages))) as $page) {
            $this->problems[] = "{$at} lists the page [{$page}] twice.";
        }
        foreach (self::leftOut($resource) as [$page, , $method]) {
            if (in_array($page->name, $pages, true)) {
                $this->problems[] = "{$at} lists the page that {$method}() leaves out. Remove one of the two.";
            }
        }
        if (in_array(HeaderPage::Edit->name, $pages, true) && $resource->isSimple()) {
            $this->problems[] = "{$at}: a simple resource has no edit page.";
        }
    }

    /**
     * The pages of a record that the resource has none of.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<array{HeaderPage, string, string}> With the name of the action that opens it, and of the method that says so.
     */
    private static function leftOut(Resource $resource): array
    {
        return [
            ...($resource->hasEditPage() ? [] : [[HeaderPage::Edit, 'edit', 'hasEditPage']]),
            ...($resource->hasViewPage() ? [] : [[HeaderPage::View, 'view', 'hasViewPage']]),
        ];
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function managers(Resource $resource): void
    {
        $at = self::at($resource);
        try {
            $registered = $this->managers->of($resource);
        } catch (LogicException|TypeError|BindingResolutionException $error) {
            $this->problems[] = "{$at}: {$error->getMessage()}";

            return;
        }
        $names = array_map(fn (RegisteredManager $one): string => $one->name, $registered);
        foreach (array_unique(array_diff_key($names, array_unique($names))) as $name) {
            $this->problems[] = "{$at}: two relation managers are of [{$name}]. Keep one.";
        }
        foreach (array_intersect_key($registered, array_unique($names)) as $one) {
            $this->manager($resource, $one);
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function manager(Resource $resource, RegisteredManager $registered): void
    {
        $at = $registered->declaredClass();
        $relationship = $registered->manager->resolveRelationship($registered->owner);
        if ($relationship->model() !== $resource->model()) {
            $this->problems[] = "{$at} names a relation of {$relationship->model()}, but the resource's model is {$resource->model()}.";

            return;
        }
        if (! array_any([HasMany::class, MorphMany::class, BelongsToMany::class, HasManyThrough::class], fn (string $kind): bool => is_a($relationship->relationType(), $kind, true))) {
            $this->problems[] = "{$at} needs a HasMany, MorphMany, BelongsToMany, MorphToMany or HasManyThrough relation, and {$registered->relation}() is a ".class_basename($relationship->relationType()).'.';

            return;
        }
        $related = $this->resourceOf($registered->related());
        if ($related === null) {
            $this->problems[] = $this->unlisted($at, $registered->related());

            return;
        }
        if ($registered->isPage && in_array($registered->slug(), self::RECORD_SEGMENTS, true)) {
            $this->problems[] = "{$at} has the page [{$registered->slug()}], which the panel has. Rename the relation.";
        }
        if ($registered->manager instanceof NestedManager && $related::class !== $registered->manager->nested::class) {
            $this->problems[] = self::at($resource)."::relationManagers() lists {$at}, and the panel's resource of {$related->model()} is ".$related::class.'. List that one.';

            return;
        }
        $managed = $this->managers->bind($resource, $registered, new ($registered->owner), 'update', related: $related);
        $served = $this->served;
        $this->served = $served === null || $related->recordStore() !== null ? null : $managed;
        if ($this->each($managed, 'form', fn (): array => $managed->resolveForm()->fields)) {
            $this->form("{$at}::form()", $managed, $managed->resolveForm());
        }
        $this->each($managed, 'table', fn (): array => [...($table = $managed->resolveTable())->columns, ...$table->filters]);
        $this->list($managed);
        $this->actions($managed);
        $this->transfers($managed);
        $this->joinRow($at, $managed);
        foreach ($managed->resolveForm()->fields as $field) {
            $settings = $field instanceof ChoosesRecords ? $field->relatedRecords()?->settings : null;
            if (! $managed->isNested() && $settings !== null && ($settings->createsOption || $settings->editsOption)) {
                $this->problems[] = "{$at}::form(): [{$field->name()}] opens an option form, which a relation manager's form can't. Drop createOptionForm() and editOptionForm().";
            }
        }
        $this->served = $served;
    }

    private function joinRow(string $at, ManagedResource $resource): void
    {
        $join = $resource->join();
        $form = $resource->registered->manager->joinRowForm();
        if ($join === null) {
            if ($form !== null) {
                $this->problems[] = "{$at}::joinRowForm(): {$resource->registered->relation}() has no join table.";
            }

            return;
        }
        $pivot = $join->getPivotClass();
        if ($form !== null) {
            $this->form("{$at}::joinRowForm()", $resource, $form, isModal: true);
            if (array_any($resource->resolveForm()->fields, fn (Field $field): bool => $field->name() === RelatedRecord::JOIN_ROW)) {
                $this->problems[] = "{$at}::form(): [".RelatedRecord::JOIN_ROW.'] is where the form edits the row of the join table. Rename the field.';
            }
        }
        foreach ($form->fields ?? [] as $field) {
            if ($field->related !== null || $field instanceof ListField || $field instanceof RichEditor || $field instanceof HoldsFiles && $field->takesFiles()) {
                $this->problems[] = "{$at}::joinRowForm(): [{$field->name()}] is a ".class_basename($field).', which only a record\'s own form takes.';
            } elseif ($field->column->model() !== $pivot) {
                $this->problems[] = "{$at}::joinRowForm(): [{$field->name()}] names a column of {$field->column->model()}, but the relation's join rows are {$pivot}. Name their model with using().";
            } elseif (! $field->isInput()) {
                $row = new $pivot;
                $row->setTable($join->getTable());
                $this->column("{$at}::joinRowForm(): [{$field->name()}]", $row, $field->name(), $field->accepts());
            }
        }
    }

    private function joinRowColumn(ManagedResource $resource, string $at, Column $column): void
    {
        $join = $resource->join();
        $model = new ($resource->model());
        $source = $column->column;
        if (! $source instanceof ModelColumn || $source->model() !== $join?->getPivotClass()) {
            $this->problems[] = "{$at} names a column of a join row that {$resource->registered->relation}() isn't using().";

            return;
        }
        $row = $source->holder();
        $row->setTable($join->getTable());
        $this->column($at, $row, $source->name(), $column->accepts());
        if ($column->isSortable || $column->isSearchable) {
            $this->problems[] = "{$at} is of the join row, which the list neither sorts by nor searches.";
        }
        if ($column->summarizers !== []) {
            $this->problems[] = "{$at} is of the join row, which has no summaries.";
        }
        if (in_array($source->name(), [$model->getKeyName(), $model->getRouteKeyName()], true)) {
            $this->problems[] = "{$at} has the name of the related record's key.";
        }
        $this->tableColumn($resource, $at, $column);
    }

    private function link(string $at, ManagedResource $resource, BuiltinAction $action): void
    {
        $relation = $resource->relation();
        $method = $resource->registered->relation;
        $kind = class_basename($relation);
        $needs = match (true) {
            $action instanceof AttachAction, $action instanceof DetachAction, $action instanceof DetachBulkAction => $resource->join() !== null ? null : 'a join table',
            $action instanceof AssociateAction, $action instanceof DissociateAction, $action instanceof DissociateBulkAction => $resource->foreignKey() !== [] ? null : 'a HasMany or a MorphMany',
            $action instanceof CreateAction => $relation instanceof HasManyThrough && $action->write === null && ! $resource->registered->overrides('createRecord') ? 'a createRecord() on the manager or createUsing() on the button, which write what no relation links,' : null,
            default => null,
        };
        if ($needs !== null) {
            $this->problems[] = "{$at} needs {$needs}, and {$method}() is a {$kind}.";

            return;
        }
        if ($action instanceof LinkAction) {
            if ($resource->resolveRecordTitle() === null) {
                $this->problems[] = "{$at} picks records by their title, and neither recordTitle() of the manager nor of ".$resource->related::class.' names one.';
            }
            foreach ($action->searched() as $column) {
                $this->named($resource, "{$at}: searchColumns()", $column, isSearched: true);
            }
        }
        if ($action instanceof DissociateAction || $action instanceof DissociateBulkAction) {
            foreach (array_keys($resource->foreignKey()) as $column) {
                if ($this->readsTables && ! $this->isNullable(new ($resource->model()), $column)) {
                    $this->problems[] = "{$at} empties [{$column}], which holds no null.";
                }
            }
        }
    }

    /**
     * A column that a list's setters name beside those that it shows.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  $column
     */
    private function named(Resource $resource, string $at, ModelColumn|RelatedColumn $column, bool $isSearched = false): void
    {
        $at .= $column instanceof RelatedColumn ? " [{$column->relation()}.{$column->name()}]" : " [{$column->name()}]";
        if ($column->model() !== $resource->model()) {
            $this->problems[] = "{$at} names a column of {$column->model()}, but the resource's model is {$resource->model()}.";

            return;
        }
        $holder = $column instanceof RelatedColumn ? $this->related($at, $column) : $column->holder();
        if ($holder === null) {
            return;
        }
        if ($column instanceof RelatedColumn && $isSearched && is_a((string) $column->relationType(), MorphTo::class, true)) {
            $this->problems[] = "{$at} can't be searched, since {$column->relation()}() is a MorphTo.";
        }
        if ($column instanceof RelatedColumn && ! $isSearched && ! $this->isToOne($column->relationType())) {
            $this->problems[] = "{$at} can't order the list, since {$column->relation()}() is a ".class_basename((string) $column->relationType()).'.';
        }
        $this->column($at, $holder, $column->name(), ValueKind::cases());
        if (in_array($column->name(), $holder->getHidden(), true)) {
            $this->problems[] = "{$at} would tell what ".$holder::class.' hides.';
        }
    }

    /**
     * The next page starts after the values of the last row, and nothing comes after a null. A related record that a scope
     * hides reads as one.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function cursor(string $at, Resource $resource, Table $table): void
    {
        $hidden = $this->tenants === null || $resource->isScopedToTenant() ? [] : array_filter($this->resources, fn (Resource $one): bool => $one->isScopedToTenant());
        $scoped = array_map(fn (Resource $one): string => $one->model(), $hidden);
        $sorts = ['defaultSort()' => array_filter(array_map(fn (Sort $level) => $level->column, $table->defaultSort))];
        foreach ($table->columns as $column) {
            $sorts += ["[{$column->name()}]" => $column->sortColumns()];
        }
        $translated = array_map(fn (Column $column): string => $column->name(), array_filter($table->columns, fn (Column $column): bool => $column instanceof TextColumn && $column->isTranslatable));
        foreach ($sorts as $place => $columns) {
            foreach ($columns as $column) {
                $isRelated = $column instanceof RelatedColumn;
                if ($column instanceof Aggregate || $isRelated && ! $this->isBelongsTo($column->relationType())) {
                    $this->problems[] = "{$at}: {$place} can't sort a list that pages by cursor, which orders by its own columns and those of a BelongsTo.";
                } elseif ($isRelated && (in_array($column->holder()::class, $scoped, true) || $column->holder()->getGlobalScopes() !== [])
                    || ! $isRelated && in_array($column->name(), $translated, true) || $this->isNullable($column->holder(), $column->name()) || $isRelated && $this->isNullable(new ($column->model()), $column->belongsTo()->getForeignKeyName())) {
                    $this->problems[] = "{$at}: {$place} may hold null, which a list that pages by cursor can't sort by.";
                }
            }
        }
    }

    /** @param class-string|null $relation */
    private function isBelongsTo(?string $relation): bool
    {
        return is_a((string) $relation, BelongsTo::class, true) && ! is_a((string) $relation, MorphTo::class, true);
    }

    /** @param class-string|null $relation */
    private function isToOne(?string $relation): bool
    {
        return $this->isBelongsTo($relation) || is_a((string) $relation, HasOne::class, true) || is_a((string) $relation, MorphOne::class, true);
    }

    private function isNullable(Model $model, string $column): bool
    {
        // The schema builder's timestamps() may hold null, and Eloquent never leaves them so.
        $isTimestamp = $model->usesTimestamps() && in_array($column, [$model->getCreatedAtColumn(), $model->getUpdatedAtColumn()], true);

        return ! $isTimestamp && $this->readsTables && ($this->columnsOf($model)[$column]['nullable'] ?? false);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>|null  $form  The fields beside it, where they aren't the resource's own.
     */
    private function item(Resource $resource, string $at, Field|Column|Filter $item, ?array $form = null): void
    {
        $column = $item->column;
        $name = $item instanceof Filter && $column === null ? $item->name : (string) $column?->name();
        // A list of related records names no column of theirs.
        $at .= $column instanceof RelatedColumn ? ' ['.implode('.', array_filter([$column->relation(), $name])).']' : " [{$name}]";
        if ($item instanceof Column && $resource instanceof ManagedResource && ManagedResource::isOfJoinRow($column)) {
            $this->joinRowColumn($resource, $at, $item);

            return;
        }

        if ($column !== null && ! $column instanceof Computed) {
            if ($column->model() !== $resource->model()) {
                $this->problems[] = "{$at} names a column of {$column->model()}, but the resource's model is {$resource->model()}.";

                return;
            }
            $isRead = match (true) {
                $column instanceof Aggregate => $this->aggregate($at, $item, $column),
                $column instanceof RelatedTrend => $this->trend($at, $column),
                default => $this->source($resource, $at, $item, $column, $form ?? $resource->resolveForm()->fields),
            };
            if (! $isRead) {
                return;
            }
        }
        if ($item instanceof Column) {
            $this->tableColumn($resource, $at, $item);
        } elseif ($item instanceof Filter) {
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}.", $item->problems()));
        } else {
            foreach (array_unique(array_filter([...$item->abilities, $item->editableAbility])) as $ability) {
                $this->itemAbility($at, $resource, $ability);
            }
        }
    }

    /**
     * Whether the model has what the item reads, so that the item's own settings are worth a check.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  ModelColumn<Model|Input, mixed>|RelatedColumn<*, mixed>  $column
     * @param  list<Field>  $form
     */
    private function source(Resource $resource, string $at, Field|Column|Filter $item, ModelColumn|RelatedColumn $column, array $form): bool
    {
        $name = $column->name();
        $holder = $column instanceof RelatedColumn ? $this->related($at, $column, $item) : $column->holder();
        if ($holder === null) {
            return false;
        }
        if ($column instanceof RelatedColumn && $item instanceof Column) {
            $relation = $column->relation();
            $type = $column->relationType();
            if ($item->isSortable && ! $this->isToOne($type)) {
                $this->problems[] = "{$at} can't be sortable(), since {$relation}() is a ".class_basename((string) $type).'.';
            }
            if ($item->isSearchable && is_a((string) $type, MorphTo::class, true)) {
                $this->problems[] = "{$at} can't be searchable(), since {$relation}() is a MorphTo.";
            }
        }
        $before = count($this->problems);
        if ($item instanceof Field && $item->related !== null) {
            $this->relatedValue($at, $resource, $item, $column);
        }
        $isRelated = $item instanceof RelatedRecord || $item instanceof Repeater && ! $item->isJson() || $item instanceof Field && $item->related !== null;
        if (! $isRelated && (! $item instanceof Field || ! $item->isInput())) {
            // A hook may take a value away before the save, which no table shows.
            $served = $this->served;
            $this->served = $served !== null && $item instanceof Field && self::hooksWrites($served) ? null : $served;
            $this->column($at, $holder, $name, $item->accepts());
            $this->served = $served;
        }
        if ($item instanceof Field && $this->tenants !== null) {
            $this->tenantField($at, $resource, $item);
            if ($item->name() === $resource->parentLink()?->getForeignKeyName()) {
                $this->problems[] = "{$at} writes the parent of a nested record, which the panel takes from the URL. Remove the field.";
            }
        }
        $this->upload($at, $resource, $item);
        if ($item instanceof Field && count($this->problems) === $before) {
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", [...$item->misuses(), ...$item->problems()]));
            $this->others($at, $form, $resource->model(), $item);
            // The server alone writes the names of a file field's uploads.
            if (! $isRelated && ! array_any($form, fn (Field $field): bool => $field instanceof FileUpload && $field->names?->name() === $item->name())) {
                $this->nullability($at, new ($resource->model()), $item);
            }
            foreach ($item instanceof MorphKey ? $item->types : ($item instanceof ChoosesRecords ? array_filter([$item->relatedRecords()]) : []) as $offered) {
                if ($item instanceof MorphKey && $this->resourceOf($offered->model) === null) {
                    $this->problems[] = $this->unlisted($at, $offered->model);
                }
                $this->offered($at, $resource, $offered);
            }
            if ($item instanceof ListField) {
                $this->items($at, $resource, $item);
            }
            if ($item instanceof RelatedRecord) {
                $this->relatedRecord($at, $resource, $item, $form);
            }
            if ($item instanceof RichEditor) {
                $this->editor($at, $resource, $item);
            }
        }
        if (($item instanceof Filter || $item instanceof Column && ($item->isSearchable || $item->isSortable)) && in_array($name, $holder->getHidden(), true)) {
            $this->problems[] = "{$at} would tell what ".$holder::class.' hides.';
        }

        return true;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  ModelColumn<Model|Input, mixed>|RelatedColumn<*, mixed>  $column
     */
    private function relatedValue(string $at, Resource $resource, Field $field, ModelColumn|RelatedColumn $column): void
    {
        $name = $field->name();
        if ($resource instanceof PageResource || $resource->recordStore() !== null) {
            $this->problems[] = "{$at} keeps its value beside a record of the database, and this form saves none.";

            return;
        }
        if (! $column instanceof ModelColumn || ! $column->isInput) {
            $this->problems[] = "{$at} keeps its value in a table of its own: name it with `input()`, since it's no column of the model.";
        } elseif ($this->readsTables && isset($this->columnsOf($column->holder())[$name]) || method_exists($column->holder(), $name)) {
            $this->problems[] = "{$at} keeps its value in a table of its own, and the model has a column or a relation of that name. Rename the field.";
        }
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", $field->related?->problems() ?? []));
    }

    private function aggregate(string $at, Field|Column|Filter|Entry $item, Aggregate $aggregate): bool
    {
        $type = $aggregate->relationType();
        if (is_a((string) $type, MorphTo::class, true)) {
            $this->problems[] = "{$at} can't be computed, since {$aggregate->relation()}() is a MorphTo.";

            return false;
        }
        $column = $aggregate->column();
        $holder = $column === null ? null : $this->related($at, $column);
        if ($column !== null && $holder !== null) {
            $this->column($at, $holder, $column->name(), $item->accepts());
            if (in_array($column->name(), $holder->getHidden(), true)) {
                $this->problems[] = "{$at} would tell what ".$holder::class.' hides.';
            }
        }

        return $column === null || $holder !== null;
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function tableColumn(Resource $resource, string $at, Column $column): void
    {
        $this->drawn($at, [$column]);
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", $column->problems()));
        if ($column->column instanceof Computed) {
            foreach ($column->sortColumns() as $sorted) {
                if (! $sorted instanceof Aggregate) {
                    $this->named($resource, "{$at}: sortableBy()", $sorted);
                }
            }
            foreach ($column->searchColumns() as $searched) {
                $this->named($resource, "{$at}: searchableBy()", $searched, isSearched: true);
            }
        }
        if ($column instanceof TextColumn && $column->linksToRelated && $column->column instanceof RelatedColumn && $this->resourceOf($column->column->holder()::class) === null) {
            $this->problems[] = $this->unlisted($at, $column->column->holder()::class);
        }
        if ($column instanceof TextColumn) {
            $this->peek($at, $column->column, $column->peeks, $column->peeked);
        }
        if ($column instanceof ProgressColumn && $column->maximum instanceof ModelColumn) {
            $this->maximum("{$at}: max()", $resource->model(), $column->maximum);
        }
        $source = $column->column;
        foreach ($column->summarizers as $summarizer) {
            if (! $source instanceof ModelColumn) {
                break;
            }
            $of = "{$at}: its {$summarizer->key()} summary";
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$of} {$problem}", $summarizer->problems()));
            $this->column($of, $source->holder(), $source->name(), $summarizer->accepts());
        }
        if ($column->description !== null) {
            $this->named($resource, "{$at}: description()", $column->description);
        }
        if ($column->ability !== null) {
            $this->itemAbility($at, $resource, $column->ability);
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function fieldsFilter(Resource $resource, string $at, Filter $filter): void
    {
        if ($filter instanceof CustomFilter) {
            $this->drawn($at, [$filter]);
        }
        foreach ($filter instanceof QueryBuilder ? $filter->offered() : [] as $constraint) {
            if ($constraint->column instanceof ModelColumn) {
                $this->named($resource, "{$at}: the constraint", $constraint->column);
            } elseif ($constraint->column->model() !== $resource->model()) {
                $this->problems[] = "{$at}: the constraint names a relation of {$constraint->column->model()}, but the resource's model is {$resource->model()}.";
            }
        }
        if (! $filter instanceof FormFilter) {
            return;
        }
        $form = $filter->form();
        $this->form($at, $resource, $form, isPage: false, isModal: true);
        foreach ($form->fields as $field) {
            $of = "{$at}: ".self::kindOf($field)." [{$field->name()}]";
            $this->input($resource, $of, $filter->inputClass(), $form->fields, $field);
            if ($field instanceof HoldsFiles || $field instanceof ListField || $field->isWriteOnly() || $field->afterStateUpdated !== null) {
                $this->problems[] = "{$of} asks the server as the user fills it in, and a filter has only its own values.";
            }
            $settings = $field instanceof ChoosesRecords ? $field->relatedRecords()?->settings : null;
            if ($settings !== null && ($settings->createsOption || $settings->editsOption || $settings->opensTable)) {
                $this->problems[] = "{$of} opens a form or a table of its options, which only the form of a resource does. Drop createOptionForm(), editOptionForm() and tableSelect().";
            }
        }
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", InputClass::problems($filter->inputClass(), $form->fields)));
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function itemAbility(string $at, Resource $resource, string $ability): void
    {
        $model = self::gated($resource);
        if ($resource instanceof SourceResource) {
            $this->ability($at, $model, $ability, takesRecord: false);

            return;
        }
        $policy = $this->gate->getPolicyFor($model);
        if (! is_object($policy)) {
            $this->problems[] = "{$at} asks for the ability [{$ability}], and {$model} has no policy.";
        } elseif (! is_callable([$policy, $ability])) {
            $this->problems[] = "{$at} asks for the ability [{$ability}], which ".$policy::class.' lacks.';
        }
    }

    /**
     * The related model that the item reads, unless it can't.
     *
     * @param  RelatedColumn<*, mixed>  $column
     */
    private function related(string $at, RelatedColumn $column, Field|Column|Filter|Entry|null $item = null): ?Model
    {
        $model = new ($column->model());
        $relation = $column->relation();
        $type = $column->relationType();
        if ($type === null) {
            $this->problems[] = "{$at}: ".$model::class." declares no relation {$relation}(). A relation is a method with its return type, such as BelongsTo.";

            return null;
        }
        $needed = match (true) {
            $item instanceof ChoosesRecords && $item->link() !== null => BelongsToMany::class,
            $item instanceof RelatedRecord && ! $this->isBelongsTo($type) => HasOne::class,
            $item instanceof Repeater => $item->isJoinTable ? BelongsToMany::class : HasMany::class,
            $item instanceof Field || $item instanceof SelectFilter => BelongsTo::class,
            default => null,
        };
        if ($needed === BelongsTo::class ? ! $this->isBelongsTo($type) : $needed !== null && ! is_a($type, $needed, true)) {
            $this->problems[] = "{$at} needs a ".class_basename($needed)." relation, and {$relation}() is a ".class_basename($type).'.';

            return null;
        }
        $related = $model->{$relation}();
        assert($related instanceof EloquentRelation);
        $holder = $related->getRelated();
        if ($this->resourceOf($holder::class)?->recordStore() !== null) {
            $this->problems[] = "{$at} reads {$relation}(), whose records a store keeps, which no query reads. Put the value on the record.";

            return null;
        }
        if (($item instanceof Field || $item instanceof Filter) && $this->resourceOf($holder::class) === null) {
            $this->problems[] = $this->unlisted($at, $holder::class);
        }

        return $holder;
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function actions(Resource $resource): void
    {
        $places = [
            'table() recordActions' => [fn (): BoundActions => $this->actions->ofRows($resource), [ActionKind::Record, ActionKind::Url]],
            'table() toolbarActions' => [fn (): BoundActions => $this->actions->ofToolbar($resource), [ActionKind::Bulk, ActionKind::Resource]],
            'indexHeaderActions()' => [fn (): BoundActions => $this->actions->ofHeader($resource, HeaderPage::Index), [ActionKind::Resource, ActionKind::PageUrl]],
            'createHeaderActions()' => [fn (): BoundActions => $this->actions->ofHeader($resource, HeaderPage::Create), [ActionKind::Resource, ActionKind::PageUrl]],
            'viewHeaderActions()' => [fn (): BoundActions => $this->actions->ofHeader($resource, HeaderPage::View), [ActionKind::Record, ActionKind::Resource, ActionKind::Url]],
            'editHeaderActions()' => [fn (): BoundActions => $this->actions->ofHeader($resource, HeaderPage::Edit), [ActionKind::Record, ActionKind::Resource, ActionKind::Url]],
        ];
        foreach (self::leftOut($resource) as [$page]) {
            unset($places[$page === HeaderPage::Edit ? 'editHeaderActions()' : 'viewHeaderActions()']);
        }
        $bound = [];
        foreach ($places as $place => [$build, $kinds]) {
            $at = self::at($resource).'::'.($resource instanceof ManagedResource && $place === 'indexHeaderActions()' ? 'headerActions()' : $place);
            $isPage = in_array($place, ['createHeaderActions()', 'editHeaderActions()'], true);
            if ($resource->lens() !== null && ($isPage || $place === 'viewHeaderActions()')) {
                continue;
            }
            if ($resource->isSimple() && $isPage) {
                if ((new ReflectionMethod($resource, rtrim($place, '()')))->getDeclaringClass()->getName() !== Resource::class) {
                    $this->problems[] = "{$at}: a simple resource has no such page. Place its actions on the table or in indexHeaderActions().";
                }

                continue;
            }
            try {
                $bound[$place] = $build()->all();
            } catch (LogicException|TypeError|BindingResolutionException $error) {
                $this->problems[] = "{$at}: {$error->getMessage()}";

                continue;
            }
            $names = [];
            foreach ($bound[$place] as $action) {
                $this->action($resource, "{$at}: [{$action->name}]", $action, in_array($action->kind, $kinds, true));
                if (in_array($action->name, $names, true)) {
                    $this->problems[] = "{$at}: two actions are [{$action->name}]. Give one a name() of its own.";
                }
                $names[] = $action->name;
            }
        }
        $store = $resource->recordStore();
        if ($store !== null && isset($bound['table() recordActions'], $bound['table() toolbarActions'])) {
            array_push($this->problems, ...array_map(fn (string $problem): string => self::at($resource).": {$problem}", StoreProblems::of($resource, $store, array_merge(...array_values($bound)))));
        }
        $deletes = array_column(array_filter(array_map(fn (BoundAction $action) => $action->definition, array_merge([], ...array_values($bound))), fn (object $one): bool => $one instanceof DeleteAction), 'write');
        if (array_any($deletes, fn (?Closure $write): bool => $write != $deletes[0])) {
            $this->problems[] = self::at($resource).': its Delete buttons share one URL, and deleteUsing() differs between them. Give each the same closure, or the resource a deleteRecord().';
        }
        $save = ['mod+s' => 'saves the form'];
        $handlers = array_map(fn (BoundAction $action): ?string => $action->handler === null ? null : $action->handler::class, $bound['indexHeaderActions()'] ?? []);
        foreach (isset($bound['table() recordActions']) ? array_diff($resource->resolveTable()->emptyStateActions, $handlers) : [] as $class) {
            $this->problems[] = self::at($resource)."::table() emptyStateActions(): {$class} isn't among the list's header actions.";
        }
        $handlers = array_map(fn (BoundAction $action): ?string => $action->handler === null ? null : $action->handler::class, $bound['table() recordActions'] ?? []);
        foreach (isset($bound['table() recordActions']) ? $resource->resolveTable()->columns : [] as $column) {
            $class = $column instanceof TextColumn ? $column->clickAction() : null;
            if ($class !== null && ! in_array($class, $handlers, true)) {
                $this->problems[] = self::at($resource)."::table(): [{$column->name()}] runs {$class}, which isn't among recordActions().";
            }
        }
        $this->keys(self::at($resource).": the list's", [...$bound['table() recordActions'] ?? [], ...$bound['indexHeaderActions()'] ?? []], []);
        $this->keys(self::at($resource).": the create page's", $bound['createHeaderActions()'] ?? [], $save);
        $neighbours = $resource->hasRecordNavigation() && $resource->recordStore() === null ? ['j' => 'opens the next record', 'k' => 'opens the previous record'] : [];
        $this->keys(self::at($resource).": the View page's", $bound['viewHeaderActions()'] ?? [], $neighbours);
        $this->keys(self::at($resource).": the edit page's", $bound['editHeaderActions()'] ?? [], [...$save, ...$neighbours]);
        foreach ($bound['table() toolbarActions'] ?? [] as $action) {
            if ($action->own() !== null && $action->own()->keyBindings !== []) {
                $this->problems[] = self::at($resource).": the toolbar's [{$action->name}] has a key binding, which runs nothing on a selection. Remove it.";
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function action(Resource $resource, string $at, BoundAction $action, bool $isPlaced): void
    {
        if (! $isPlaced) {
            $this->problems[] = "{$at} can't run there: it runs on ".match ($action->kind) {
                ActionKind::Record => 'one record, so place it on the rows, or in the header of a record\'s page.',
                ActionKind::Bulk => 'the selected records, so place it in the toolbar.',
                ActionKind::Resource => 'no record, so place it in a page\'s header or in the toolbar.',
                ActionKind::Form => 'a form as the user fills it in, so place it in one of its sections or callouts.',
                default => 'no selection, so place it on the rows or in a page\'s header.',
            };
        }
        $this->colors($at, $action->definition);
        if ($action->definition instanceof BuiltinAction) {
            $this->builtin($resource, $at, $action->definition);
        } elseif ($resource instanceof ManagedResource && $action->own()?->isDownload) {
            $this->problems[] = "{$at} downloads a file, which a relation manager's rows can't. Place it on the related resource's own pages.";
        }
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", $action->problems()));
        $own = $action->own();
        if ($own !== null && $own->isQueued) {
            $this->queued[$at] = $own->timeout ?? ActionQueue::TIMEOUT;
            if ($resource instanceof PageResource && $resource->page instanceof PanelActionsPage) {
                $this->problems[] = "{$at} runs on the queue, which an action of a menu can't.";
            }
        }
        $handler = $action->handler;
        if ($handler !== null) {
            $form = $resource instanceof PageResource && $handler instanceof FormAction && $resource->page instanceof Page ? $resource->page->data() : null;
            if ($handler->model() !== ($form ?? $resource->model())) {
                $this->problems[] = match (true) {
                    $form !== null => "{$at} runs on a form of {$handler->model()}, and the page's data is {$form}.",
                    $resource instanceof PageResource => "{$at} runs on a {$handler->model()}, and a page has no model: extend PageAction.",
                    default => "{$at} runs on a {$handler->model()}, but the resource's model is {$resource->model()}.",
                };
            }
            $ability = $handler->ability();
            if ($ability !== null) {
                $this->ability($at, $handler instanceof PageAction ? $handler->abilityModel() ?? NoRecord::class : self::gated($resource), $ability, takesRecord: ! $resource instanceof PageResource && ($action->isOnRecords() || $action->kind === ActionKind::Form));
            }
        }
        if ($action->definition instanceof UrlAction && $action->definition->ability !== null) {
            $of = $action->definition->abilityModel;
            $this->ability($at, $of ?? self::gated($resource), $action->definition->ability, takesRecord: $of === null && $action->isOnRecords());
        }
        $content = $action->content();
        if ($content !== null) {
            $this->entries("{$at}: content()", $resource, $content, isModal: true);
        }
        if ($action->form !== null) {
            $this->form($at, $resource, $action->form, isModal: true);
        }
        foreach ($action->fields as $field) {
            $this->input($resource, "{$at}: ".self::kindOf($field)." [{$field->name()}]", $action->own()->input ?? NoInput::class, $action->fields, $field);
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
            $this->problems[] = "{$at} ".$this->withoutTrash($resource);

            return;
        }
        foreach ($resource instanceof ManagedResource ? [] : self::leftOut($resource) as [, $name, $method]) {
            if ($action->builtin() === $name) {
                $this->problems[] = "{$at} opens the page that {$method}() leaves out. Remove one of the two.";
            }
        }
        if ($action instanceof ImpersonateAction) {
            if ($resource instanceof ManagedResource || $resource->model() !== $this->impersonated) {
                $this->problems[] = "{$at} acts as the user of a row: place it on the resource of the panel's users, in a panel with `impersonation()`.";
            }

            return;
        }
        if ($ofTrash) {
            $this->ability($at, $resource->model(), $action->builtin() === 'restore' ? 'restore' : 'forceDelete', takesRecord: true);
        }
        if ($action instanceof TransferAction) {
            if (($action->builtin() === 'export' ? $resource->resolveExporter() : $resource->resolveImporter()) === null) {
                $this->problems[] = "{$at} opens the dialog of ".self::at($resource)."::{$action->builtin()}(), which gives none.";
            }

            return;
        }
        if ($action instanceof EditAction && $action->write !== null && ! $resource->isSimple()) {
            $this->problems[] = "{$at} opens the edit page, whose form saves through the resource. Move saveUsing() to ".self::at($resource).'::saveRecord().';
        }
        if ($resource instanceof ManagedResource) {
            $action instanceof ReplicateAction && ! $isNestedList
                ? $this->problems[] = "{$at} copies a record through its resource's create. Place it on the related resource's own pages."
                : $this->link($at, $resource, $action);
        } elseif (in_array($action::class, [CreateAction::class, AttachAction::class, AssociateAction::class, DetachAction::class, DissociateAction::class, DetachBulkAction::class, DissociateBulkAction::class], true)) {
            $this->problems[] = "{$at} works on the records of a relation: place it in a relation manager.";
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function withoutTrash(Resource $resource): string
    {
        return $resource->recordStore() !== null ? 'finds nothing, as a store keeps no deleted record. Remove it.' : ($resource instanceof ManagedResource
            ? 'finds nothing, as a relation manager leaves out the deleted records. Place it on the related resource\'s own table.'
            : "finds nothing, as {$resource->model()} keeps no deleted record. Use SoftDeletes on the model.");
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function widgetsOf(Resource $resource): void
    {
        $at = self::at($resource);
        try {
            $widgets = WidgetProps::placed([...$resource->headerWidgets(), ...$resource->footerWidgets()]);
        } catch (InvalidArgumentException $error) {
            $this->problems[] = "{$at}: {$error->getMessage()}";

            return;
        }
        $this->widgets($at, $widgets, $resource->model());
    }

    /**
     * @param  list<Placement<*>>  $widgets
     * @param  class-string<Model>|null  $model  Whose policy decides where a widget names none.
     */
    private function widgets(string $at, array $widgets, ?string $model, bool $isOfRecord = false): void
    {
        $placed = [];
        foreach ($widgets as $widget) {
            $name = $widget->widget()->name();
            $onIt = "{$at}: ".class_basename($widget->widget);
            if (preg_match('/^[a-z0-9]+(?:-[a-z0-9]+)*$/D', $name) !== 1) {
                $this->problems[] = "{$onIt} has the name [{$name}], which isn't in kebab case.";
            }
            foreach ($widget->pages as $page) {
                if (isset($placed[$name][$page->name])) {
                    $this->problems[] = "{$onIt} and ".class_basename($placed[$name][$page->name])." are both [{$name}] on one page, which keeps their state by it. Drop one, or give it a `name()` of its own.";
                    break;
                }
                $placed[$name][$page->name] = $widget->widget;
            }
            foreach ($widget->models as $followed) {
                $lists = array_filter($this->resources, fn (Resource $resource): bool => $resource->model() === $followed);
                if ($lists === []) {
                    $this->problems[] = "{$onIt} is live() with {$followed}, whose records no resource of the panel lists.";
                } elseif (array_all($lists, fn (Resource $resource): bool => $resource->parentResource() !== null)) {
                    $this->problems[] = "{$onIt} is live() with {$followed}, whose lists are each under a parent record and told of apart. Leave it out.";
                }
            }
            $shown = $widget->widget();
            $nested = $shown instanceof ResourceWidget ? $this->resources[$shown->resource()] ?? null : null;
            if ($nested?->parentResource() !== null) {
                $this->problems[] = "{$onIt} shows the table of ".$nested::class.', whose records have their pages under a parent record. Show another resource\'s.';
            }
            if ($shown instanceof CalendarWidget && $nested !== null && $nested->resolveTable()->calendar === null) {
                $this->problems[] = "{$onIt} shows the calendar of ".$nested::class.', whose table has none. Give it one with `calendar()`.';
            }
            if ($widget->ability !== null) {
                $this->ability($onIt, $widget->abilityModel ?? $model, $widget->ability, takesRecord: $widget->abilityModel === null && $model !== null && ($isOfRecord || ! in_array(HeaderPage::Index, $widget->pages, true)));
            }
        }
    }

    /** @param class-string<Model>|null $model */
    private function ability(string $at, ?string $model, string $ability, bool $takesRecord): void
    {
        $policy = $model === null ? null : $this->gate->getPolicyFor($model);
        if (is_object($policy) && is_callable([$policy, $ability])) {
            if (! $takesRecord && method_exists($policy, $ability) && (new ReflectionMethod($policy, $ability))->getNumberOfRequiredParameters() > 1) {
                $this->problems[] = "{$at} runs on no record, and ".$policy::class."::{$ability}() takes one.";
            }
        } elseif (! $this->gate->has($ability)) {
            $this->problems[] = "{$at} asks for the ability [{$ability}], which ".match (true) {
                is_object($policy) => $policy::class.' lacks.',
                $model === null => 'no gate has. Name the model whose policy to ask.',
                $model === NoRecord::class => 'no gate has.',
                default => "no policy of {$model} and no gate has.",
            };
        }
    }

    /**
     * A field of an action's modal or of a page.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  class-string<Input>  $input
     * @param  list<Field>  $fields  Those of the form.
     */
    private function input(Resource $resource, string $at, string $input, array $fields, Field $field): void
    {
        $column = $field->column;
        if ($field instanceof RelatedRecord) {
            return;
        }
        if ($field instanceof Repeater && ! $field->isJson()) {
            $this->problems[] = "{$at} writes related records with the record's own form, and an action has none: keep its items in the action's input.";

            return;
        }
        if ($column instanceof RelatedColumn) {
            // A page has no model of its own.
            if ($column->model() !== $resource->model() && ! $resource instanceof PageResource) {
                $this->problems[] = "{$at} names a relation of {$column->model()}, but the resource's model is {$resource->model()}.";
            } else {
                $this->related($at, $column, $field);
            }
        } elseif (! $column->isOfAction()) {
            $this->problems[] = "{$at} names a column of {$column->model()}. A modal's field fills the action's input: take it from the closure's first argument.";

            return;
        } else {
            $this->held($at, $field, $column);
        }
        $this->upload($at, $resource, $field);
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", [...$field->misuses(), ...$field->problems()]));
        $this->others($at, $fields, $input, $field);
        foreach (array_unique(array_filter([...$field->abilities, $field->editableAbility])) as $ability) {
            $this->ability($at, self::gated($resource), $ability, takesRecord: false);
        }
        if ($field instanceof ListField) {
            $this->items($at, $resource, $field);
        }
        if ($field instanceof RichEditor) {
            $this->editor($at, $resource, $field);
        }
    }

    /**
     * What an input's own type tells of the field's value.
     *
     * @param  ModelColumn<Model|Input, mixed>  $column
     */
    private function held(string $at, Field $field, ModelColumn $column): void
    {
        $cast = $column->cast();
        $kind = $cast === null ? null : ValueKind::ofCast($cast);
        if ($kind !== null && ! in_array($kind, $field->accepts(), true)) {
            $this->problems[] = "{$at} takes ".implode(' or ', array_column($field->accepts(), 'value')).", and the input holds {$kind->value}.";
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function items(string $at, Resource $resource, ListField $list): void
    {
        $isRelated = $list instanceof RelatedRecord || $list instanceof Repeater && ! $list->isJson() && ! $list->isJoinTable;
        $model = $list->itemForms()[0]->class;
        $related = $isRelated ? (is_a($model, Model::class, true) ? $this->resourceOf($model) : null) : $resource;
        if ($related === null) {
            return;
        }
        if ($list instanceof Repeater && $list->isJoinTable && $list->relation !== null) {
            $relation = self::joinTable($list->relation);
            if ($relation->getPivotClass() !== $model) {
                $this->problems[] = "{$at}: the rows of {$list->relation->relation()}() are of {$relation->getPivotClass()}, and the repeater reads {$model}. Name it with the relation's `using()`.";

                return;
            }
        }
        foreach ($list->itemForms() as $item) {
            $here = $item->block === null ? $at : "{$at} [{$item->block}]";
            foreach (array_filter($item->form->fields, fn (Field $field): bool => $field->isTranslatable()) as $field) {
                $this->problems[] = "{$here}: [{$field->name()}] is translatable(), which only a field of the form itself is.";
            }
            $this->form($here, $related, $item->form, isItem: true);
            foreach ($item->form->fields as $field) {
                $of = "{$here}: ".self::kindOf($field);
                if ($isRelated) {
                    $this->item($related, $of, $field, $item->form->fields);
                    $refused = match (true) {
                        RecordForm::isCurrentPassword($field) => 'asks for the current password, which only the form itself does.',
                        $field->related !== null => 'keeps its value in a table of its own, which only a field of the form itself does.',
                        $field instanceof ChoosesRecords && $field->link() !== null => 'links several records, which only a field of the form itself does.',
                        $field instanceof ChoosesRecords && $field->relatedRecords()?->settings->ignoresRecord && $field->relatedRecords()->model === $related->model() => 'leaves out the record of the page, which isn\'t the one that it is of: drop `ignoreRecord()`.',
                        default => null,
                    };
                    if ($refused !== null) {
                        $this->problems[] = "{$of} [{$field->name()}] {$refused}";
                    }
                } elseif ($list instanceof Repeater && $list->isJoinTable) {
                    $this->joinField($of, $list, $item, $field);
                } elseif (! $this->isNamed($field)) {
                    $this->problems[] = "{$of} reads a relation, and an item in a column has none.";
                } else {
                    $this->itemField("{$of} [{$field->name()}]", $resource, $item, $field);
                }
            }
            if (is_a($item->class, Input::class, true)) {
                array_push($this->problems, ...array_map(fn (string $problem): string => "{$here}: {$problem}", InputClass::problems($item->class, array_values(array_filter($item->form->fields, $this->isNamed(...))))));
            }
        }
        if ($isRelated && $list instanceof Repeater) {
            $this->relatedItems($at, $list);
        }
    }

    /**
     * What the one related record of a layout can't hold, beside what no item can.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $beside
     */
    private function relatedRecord(string $at, Resource $resource, RelatedRecord $record, array $beside): void
    {
        $relation = $record->relation === null ? null : (new ($record->relation->model()))->{$record->relation->relation()}();
        $form = $record->itemForms()[0]->form;
        foreach ($form->fields as $field) {
            $settings = $field instanceof ChoosesRecords ? $field->relatedRecords()?->settings : null;
            $refused = match (true) {
                $field->isDistinct => 'is `distinct()` among the items of a list, and one record is none.',
                $field instanceof MorphKey => 'chooses the model of its record too, which only a field of the form itself does.',
                $settings !== null && ($settings->createsOption || $settings->editsOption || $settings->opensTable) => 'opens a form or a table of its options, which only a field of the form itself does.',
                $relation instanceof HasOne && $field->name() === $relation->getForeignKeyName() => 'is the key that the relation sets. Remove the field.',
                default => null,
            };
            if ($refused !== null) {
                $this->problems[] = "{$at}: [{$field->name()}] {$refused}";
            }
        }
        if (array_any($form->layouts(), fn (Layout $layout): bool => $layout instanceof Step && $layout->afterValidation !== null)) {
            $this->problems[] = "{$at}: a step runs afterValidation(), which only the form's own wizard does.";
        }
        if ($relation instanceof HasOne && $relation->isOneOfMany()) {
            $this->problems[] = "{$at} picks its record among several: edit it in its own resource, or through a HasOne without ofMany().";
        }
        if (! $relation instanceof BelongsTo) {
            return;
        }
        $key = $relation->getForeignKeyName();
        if (array_any($beside, fn (Field $field): bool => $this->isNamed($field) && $field->name() === $key)) {
            $this->problems[] = "{$at} edits the related record, and a field writes [{$key}], which relates another. Keep one of the two.";
        }
        $column = ! $this->readsTables ? null : $this->columnsOf(new ($resource->model()))[$key] ?? null;
        $base = $record->base();
        if ($column !== null && ! $column['nullable'] && (! $record->showsOn(Operation::Create) || $base->visibleWhen instanceof Expr || $base->hiddenWhen instanceof Expr || $record->abilitiesToSee() !== [])) {
            $this->problems[] = "{$at} may be hidden on the create page, and [{$key}] takes no null.";
        }
    }

    /** @param Repeater<*> $list */
    private function relatedItems(string $at, Repeater $list): void
    {
        $relation = $list->relation === null ? null : (new ($list->relation->model()))->{$list->relation->relation()}();
        assert($relation instanceof HasMany);
        $owner = $relation->getForeignKeyName();
        if (array_any($list->itemForms()[0]->form->fields, fn (Field $field): bool => $this->isNamed($field) && $field->name() === $owner)) {
            $this->problems[] = "{$at}: an item writes [{$owner}], which the relation sets. Remove the field.";
        }
        if ($list->order() !== null) {
            $this->column("{$at}: orderColumn() [{$list->order()}]", $relation->getRelated(), $list->order(), [ValueKind::Number]);
        }
    }

    /**
     * @param  RelatedColumn<*, mixed>  $column
     * @return BelongsToMany<Model, Model>
     */
    private static function joinTable(RelatedColumn $column): BelongsToMany
    {
        $relation = (new ($column->model()))->{$column->relation()}();
        assert($relation instanceof BelongsToMany);

        return $relation;
    }

    /**
     * A field of a join table's row, which has no policy.
     *
     * @param  Repeater<*>  $list
     */
    private function joinField(string $at, Repeater $list, ItemForm $item, Field $field): void
    {
        $relation = $list->relation === null ? null : self::joinTable($list->relation);
        assert($relation !== null);
        if ($field === $item->form->fields[0]) {
            // It chooses the related record.
            return;
        }
        if ($field->column instanceof RelatedColumn || $field->related !== null || $field instanceof MorphKey || $field instanceof ListField || $field->abilities !== [] || $field->editableAbility !== null) {
            $this->problems[] = "{$at} needs a record of its own, and the row of a join table is none.";

            return;
        }
        $at .= " [{$field->name()}]";
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", [...$field->misuses(), ...$field->problems()]));
        if (! $field->isInput()) {
            $row = $relation->newPivot();
            $this->column($at, $row, $field->name(), $field->accepts());
            $this->nullability($at, $row, $field);
        }
        $this->others($at, $item->form->fields, $item->class, $field);
    }

    /**
     * A field of an item that a column keeps.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function itemField(string $at, Resource $resource, ItemForm $item, Field $field): void
    {
        $refused = match (true) {
            $field instanceof Repeater && ! $field->isJson() => 'writes related records, and an item in a column has none.',
            $field->column instanceof RelatedColumn, $field instanceof MorphKey => 'reads a relation, and an item in a column has none.',
            $field->isWriteOnly() || RecordForm::isCurrentPassword($field) => 'is never shown again, so the next save would lose it: keep it on the record.',
            $field->column->isInput => 'is a value that no item keeps.',
            $field instanceof ChoosesRecords && $field->relatedRecords()?->settings->createForm !== null => 'creates its options in a form, which only a field of the form itself opens.',
            default => null,
        };
        $column = $field->column;
        if ($refused !== null || $column instanceof RelatedColumn) {
            $this->problems[] = "{$at} {$refused}";

            return;
        }
        if ($column->model() !== $item->class) {
            $this->problems[] = "{$at} names a column of {$column->model()}, and the item is of {$item->class}: take it from the closure's argument.";

            return;
        }
        $this->held($at, $field, $column);
        array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", [...$field->misuses(), ...$field->problems()]));
        $this->others($at, $item->form->fields, $item->class, $field);
        $this->parents($at, $item->form->fields, $field);
        foreach (array_unique(array_filter([...$field->abilities, $field->editableAbility])) as $ability) {
            $this->itemAbility($at, $resource, $ability);
        }
        foreach ($field instanceof ChoosesRecords ? array_filter([$field->relatedRecords()]) : [] as $offered) {
            if ($this->resourceOf($offered->model) === null) {
                $this->problems[] = $this->unlisted($at, $offered->model);
            }
            $this->offered($at, $resource, $offered);
        }
        if ($field instanceof ListField) {
            $this->items($at, $resource, $field);
        }
        if ($field instanceof RichEditor) {
            $this->editor($at, $resource, $field);
        }
    }

    /**
     * What a rich editor's blocks and mentions need.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function editor(string $at, Resource $resource, RichEditor $editor): void
    {
        if ($editor->mentioned !== null) {
            if ($this->resourceOf($editor->mentioned->model) === null) {
                $this->problems[] = $this->unlisted($at, $editor->mentioned->model);
            }
            $this->offered($at, $resource, $editor->mentioned);
        }
        foreach ($editor->contentRules()->blocks as $id => $block) {
            $form = $block::form(new Columns($block));
            $here = "{$at} [{$id}]";
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$here}: {$problem}", InputClass::problems($block, $form->fields)));
            if ($form->layouts() !== [] && array_any($form->layouts(), fn (Layout $layout): bool => $layout->actions() !== [] || $layout->shown->abilities !== [])) {
                $this->problems[] = "{$here}: a layout of a block's form has actions or an ability, which only the resource's own form has.";
            }
            foreach ($form->fields as $field) {
                $of = "{$here}: ".self::kindOf($field)." [{$field->name()}]";
                $isOwn = ! $field->column instanceof RelatedColumn && $field->column->model() === $block && ! $field instanceof ListField && ! $field instanceof HoldsFiles && ! $field->isWriteOnly() && ! $field->column->isInput
                    && ! ($field instanceof ChoosesRecords && $field->relatedRecords() !== null) && ! $field instanceof MorphKey && ! ($field instanceof Select && $field->parentsOfOptions() !== [])
                    && $field->abilities === [] && $field->editableAbility === null && $field->afterStateUpdated === null;
                if (! $isOwn) {
                    $this->problems[] = "{$of} asks the server as the user fills it in, and the form of a block has only its own values.";

                    continue;
                }
                array_push($this->problems, ...array_map(fn (string $problem): string => "{$of} {$problem}", [...$field->misuses(), ...$field->problems()]));
                $this->others($of, $form->fields, $block, $field);
            }
        }
    }

    /** @param list<Field> $form */
    private function parents(string $at, array $form, Field $field): void
    {
        $missing = $field instanceof Select ? array_diff($field->parentsOfOptions(), array_map(fn (Field $one): string => $one->name(), array_filter($form, $this->isNamed(...)))) : [];
        if ($missing !== []) {
            $this->problems[] = "{$at} finds its options from [".implode('], [', $missing).'], which the form has no field of.';
        }
    }

    /**
     * @param  list<BoundAction>  $actions
     * @param  array<string, string>  $taken
     */
    private function keys(string $page, array $actions, array $taken): void
    {
        $bound = [];
        foreach ($actions as $action) {
            foreach ($action->own()->keyBindings ?? [] as $binding) {
                $shortcut = $binding->shortcut();
                $use = $binding->taken() ?? $taken[$shortcut] ?? (isset($bound[$shortcut]) && $bound[$shortcut] !== $action->name ? "runs [{$bound[$shortcut]}]" : null);
                if ($use !== null) {
                    $this->problems[] = "{$page} [{$action->name}] binds {$shortcut}, which {$use}. Give it another key.";
                }
                $bound[$shortcut] = $action->name;
            }
        }
    }

    /**
     * What a field's rules read beside its own column.
     *
     * @param  list<Field>  $form  The fields beside it.
     * @param  class-string<Model|Input>  $model  What the form fills.
     */
    private function others(string $at, array $form, string $model, Field $field): void
    {
        $others = $field->reads === [] ? [] : array_filter($form, $this->isNamed(...));
        foreach ($field->reads as $column) {
            if ($column->model() !== $model || ! array_any($others, fn (Field $other): bool => $other->name() === $column->name())) {
                $this->problems[] = "{$at} has a rule that reads [{$column->name()}], and the form has no field of it.";
            }
        }
        foreach ($field->lookups as $lookup) {
            if ($lookup->column !== null) {
                $this->column("{$at}: {$lookup->kind->value} [{$lookup->column->name()}]", $lookup->column->holder(), $lookup->column->name(), ValueKind::cases());
            } elseif ($field->isInput() || $field->related !== null || is_a($model, Input::class, true)) {
                $this->problems[] = "{$at} is a value that no record holds, so no other can have it: name a column with `uniqueIn()`.";
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function offered(string $at, Resource $resource, OfferedRecords $offered): void
    {
        $related = $this->resourceOf($offered->model);
        if ($related === null) {
            return;
        }
        $model = new ($offered->model);
        $settings = $offered->settings;
        $this->column("{$at}, by [{$offered->title}]", $model, $offered->title, [ValueKind::Text]);
        if ($offered->parent !== null) {
            $this->column("{$at}, nested by [{$offered->parent}]", $model, $offered->parent, [ValueKind::Text, ValueKind::Number]);
        }
        foreach ($settings->searched as $column) {
            if ($column->holder()::class !== $offered->model) {
                $this->problems[] = "{$at} searches [{$column->name()}] of ".$column->holder()::class.", and it offers records of {$offered->model}.";

                continue;
            }
            $this->column("{$at}, searched by [{$column->name()}]", $model, $column->name(), ValueKind::cases());
        }
        foreach ([$offered->title, ...array_map(fn ($column): string => $column->name(), $settings->searched)] as $name) {
            if (in_array($name, $model->getHidden(), true)) {
                $this->problems[] = "{$at} would tell what {$offered->model} hides, its [{$name}].";
            }
        }
        if ($settings->ignoresRecord && $offered->model !== $resource->model()) {
            $this->problems[] = "{$at} offers records of {$offered->model}, which the form doesn't edit: drop `ignoreRecord()`.";
        }
        if (($settings->createsOption || $settings->editsOption) && ! $related->isPlaced()) {
            $this->problems[] = "{$at} opens an option form of ".$related::class.', whose records are nested under a parent that the form names nowhere. Drop createOptionForm() and editOptionForm().';
        }
        if ($settings->createForm !== null) {
            $this->createForm("{$at}: createOptionFormUsing()", $related, $offered);
        }
    }

    /** @param \Halogen\Resource<Model> $related */
    private function createForm(string $at, Resource $related, OfferedRecords $offered): void
    {
        $form = $offered->createForm();
        if ($form === null) {
            $this->problems[] = "{$at} returns no Form.";

            return;
        }
        $this->form($at, $related, $form);
        $own = [];
        foreach ($related->resolveForm()->fields as $field) {
            $own[$field->name()] = $field;
        }
        $names = array_map(fn (Field $field): string => $field->name(), array_filter($form->fields, $this->isNamed(...)));
        $unknown = array_diff($names, array_keys($own));
        $missing = array_diff(array_keys(array_filter($own, fn (Field $field): bool => $field->requiresOn(Operation::Create) && $field->writesOn(Operation::Create) && $field->defaults() === [])), $names);
        if ($unknown !== []) {
            $this->problems[] = "{$at} has [".implode('], [', $unknown).'], which '.$related::class."'s own form lacks.";
        }
        if ($missing !== []) {
            $this->problems[] = "{$at} leaves out [".implode('], [', $missing).'], which '.$related::class.' requires.';
        }
        foreach ($form->fields as $field) {
            $this->item($related, "{$at}: ".class_basename($field), $field);
        }
    }

    /**
     * @param  class-string<Model>  $model
     * @return \Halogen\Resource<Model>|null
     */
    private function resourceOf(string $model): ?Resource
    {
        return array_find($this->resources, fn (Resource $resource): bool => $resource->model() === $model);
    }

    /** @param class-string<Model> $model */
    private function unlisted(string $at, string $model): string
    {
        return "{$at}: the panel has no resource of {$model}, whose query and policy say which records it offers.";
    }

    // A field of a relation that the model lacks, or of another kind, can't tell its name.
    private static function kindOf(Field|Column|Filter $item): string
    {
        return match (true) {
            $item instanceof MorphKey => 'MorphToSelect',
            $item instanceof RelatedRecord => 'Related record',
            default => class_basename($item),
        };
    }

    private function isNamed(Field $field): bool
    {
        return ! $field->column instanceof RelatedColumn || $field instanceof Repeater || $field instanceof RelatedRecord || is_a($field->column->relationType() ?? '', BelongsTo::class, true);
    }

    /** @param list<ValueKind> $accepted */
    private function column(string $at, Model $model, string $name, array $accepted): void
    {
        $cast = $model->getCasts()[$name] ?? null;
        $kind = $cast === null ? null : ValueKind::ofCast($cast);
        if ($this->readsTables) {
            $columns = $this->columnsOf($model);
            if (! isset($columns[$name])) {
                $this->problems[] = $this->missing[] = $columns === []
                    ? "The database has no table [{$model->getTable()}], which ".$model::class.' reads: run its migration.'
                    : "{$at}: the table [{$model->getTable()}] has no column [{$name}].".self::suggestion(self::nearest($name, array_keys($columns)));

                return;
            }
            $kind ??= $cast === null ? ValueKind::ofColumn($columns[$name]) : null;
        } elseif ($this->served !== null) {
            $this->misspelt($at, $model, $name, $this->served);
        }
        if ($kind !== null && ! in_array($kind, $accepted, true)) {
            $this->problems[] = "{$at} takes ".implode(' or ', array_column($accepted, 'value')).", and the column holds {$kind->value}.";
        }
    }

    /**
     * Refuses a name only where a column has nearly the same and nothing else could give the value, so that no page fails
     * that works. The doctor and the panel's test report every name that a table lacks.
     *
     * @param  \Halogen\Resource<Model>  $served
     */
    private function misspelt(string $at, Model $model, string $name, Resource $served): void
    {
        try {
            $columns = $this->columnsOf($model);
        } catch (QueryException) {
            // The page may read another database than this table's.
            return;
        }
        $nearest = isset($columns[$name]) ? null : self::nearest($name, array_keys($columns));
        if ($nearest === null || self::isComputed($model, $name) || self::selectsItsOwn($model::class === $served->model() ? $served->scopedQuery(...) : $model->newQuery(...))) {
            return;
        }
        $this->problems[] = $this->missing[] = "{$at}: the table [{$model->getTable()}] has no column [{$name}].".self::suggestion($nearest);
    }

    /** Whether the model itself makes the value, or takes it apart. */
    private static function isComputed(Model $model, string $name): bool
    {
        $cast = Str::before((string) ($model->getCasts()[$name] ?? ''), ':');

        return $model->hasGetMutator($name) || $model->hasSetMutator($name) || $model->hasAttributeMutator($name) || class_exists($cast) && ! enum_exists($cast);
    }

    /** @param Closure(): Builder<covariant Model> $query */
    private static function selectsItsOwn(Closure $query): bool
    {
        try {
            return $query()->toBase()->columns !== null;
        } catch (Throwable) {
            // The host's query may need the user, whom nothing has read yet.
            return true;
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private static function hooksWrites(Resource $resource): bool
    {
        return array_any(
            ['mutateBeforeFill', 'mutateBeforeCreate', 'mutateBeforeSave', 'beforeCreate', 'beforeSave', 'createRecord', 'saveRecord'],
            fn (string $hook): bool => $resource instanceof ManagedResource
                ? $resource->registered->overrides($hook)
                : (new ReflectionMethod($resource, $hook))->getDeclaringClass()->getName() !== Resource::class,
        );
    }

    /** @param list<string> $names */
    private static function nearest(string $name, array $names): ?string
    {
        // Symfony's console allows a third of the name, which is too little for `titel` to find `title`.
        $distances = array_filter(array_combine($names, array_map(fn (string $other): int => levenshtein($name, $other), $names)), fn (int $distance): bool => $distance <= max(2, strlen($name) / 3));

        return $distances === [] ? null : (string) array_search(min($distances), $distances, true);
    }

    private static function suggestion(?string $nearest): string
    {
        return $nearest === null ? '' : " Did you mean [{$nearest}]?";
    }

    private function nullability(string $at, Model $model, Field $field): void
    {
        $column = ! $this->readsTables ? null : $this->columnsOf($model)[$field->name()] ?? null;
        if ($column !== null && ! $column['nullable'] && ! $field->isTranslatable() && $field->mayWriteNull()) {
            $this->problems[] = "{$at} may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.";
        }
    }

    /** @return array<string, array{type_name: string, type: string, nullable: bool}> */
    private function columnsOf(Model $model): array
    {
        $key = $model->getConnection()->getName().':'.$model->getTable();

        return $this->tables[$key] ??= array_column($model->getConnection()->getSchemaBuilder()->getColumns($model->getTable()), null, 'name');
    }
}
