<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Accounts\AccountResource;
use Halogen\Accounts\Login;
use Halogen\Accounts\Registration;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Action\Page as HeaderPage;
use Halogen\Action\TransferAction;
use Halogen\Authorization\AbilityProblems;
use Halogen\Eloquent\MisplacedColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Files\TakesUploads;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Form\FormTree;
use Halogen\Http\DashboardFilters;
use Halogen\Http\DashboardLayouts;
use Halogen\Http\FieldOptions;
use Halogen\Http\PageResource;
use Halogen\Http\Pages\OfRecord;
use Halogen\Http\PanelActionsPage;
use Halogen\Support\HostMethod;
use Halogen\Support\Responsive;
use Halogen\Widgets\Placement;
use Halogen\Widgets\WidgetProps;
use Illuminate\Contracts\Container\BindingResolutionException;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use InvalidArgumentException;
use LogicException;
use ReflectionMethod;
use TypeError;

/**
 * The pages that a host adds: of the panel, of a record and of an account, and the dashboards.
 *
 * @internal
 */
final readonly class PageProblems
{
    public function __construct(private DeclarationCheck $check) {}

    public function page(PageResource $resource): void
    {
        $page = $resource->page;
        $at = $resource->declaredClass();
        $takesRecord = $page instanceof OfRecord;
        // `update` opens the record's pages where its policy has no `view`.
        if (! $takesRecord || $page->ability() !== 'view') {
            $this->check->abilities->ability("{$at}::ability()", AbilityProblems::gated($resource), $page->ability(), takesRecord: $takesRecord || $resource->givesRecord());
        }
        $holder = $resource->parentResource();
        if ($holder !== null) {
            $this->check->resources->recordSegment($at, $holder, $resource->slug());
        }
        $places = match (true) {
            ! $page instanceof PanelActionsPage => "{$at}::headerActions()",
            $page->slug() === 'user-menu' => 'userMenuItems()',
            $page->slug() === 'tenant-menu' => 'tenantMenuItems()',
            default => 'a multi-factor authentication provider',
        };
        try {
            $bound = $this->check->boundActions->ofHeader($resource, HeaderPage::Index)->all();
        } catch (LogicException|TypeError|BindingResolutionException $error) {
            $bound = [];
            $this->check->problems[] = "{$places}: ".MisplacedColumn::reason($error);
        }
        foreach ($bound as $action) {
            $this->check->actions->action($holder ?? $resource, "{$places}: [{$action->name}]", $action, in_array($action->kind, $holder === null ? [ActionKind::Resource, ActionKind::PageUrl] : [ActionKind::Record, ActionKind::Resource, ActionKind::Url], true));
            if ($holder !== null && $action->definition instanceof TransferAction) {
                $this->check->problems[] = "{$places}: [{$action->name}] opens the dialog of a list, which the page has none of. Place it on the table or in indexHeaderActions().";
            }
        }
        foreach (DeclarationCheck::twice(array_map(fn (BoundAction $action): string => $action->name, $bound)) as $name) {
            $this->check->problems[] = "{$places}: two actions are [{$name}]. Give one a name() of its own.";
        }
        $this->check->actions->keys("{$places}: the page's", $bound, $page instanceof FormPage ? ['mod+s' => 'saves the form'] : []);
        if ($page instanceof CustomPage) {
            $this->customPage($page);
            $this->values($resource, $page, $bound);
        } elseif ($page instanceof Page) {
            $this->formPage($resource, $page);
        } elseif ($page instanceof Dashboard) {
            $this->dashboard($resource, $page);
        }
    }

    public function accountPage(AccountResource $resource): void
    {
        $at = $resource->page::class.'::form()';
        /** @var class-string<Input> $data */
        $data = $resource->page->data();
        try {
            $form = $resource->resolveForm();
        } catch (TypeError $error) {
            $this->check->problems[] = "{$at}: ".MisplacedColumn::reason($error);

            return;
        }
        $this->check->forms->form($at, $resource, $form, isModal: true);
        foreach ($form->fields as $field) {
            $name = "{$at}: ".class_basename($field)." [{$field->name()}]";
            $this->check->fields->input($resource, $name, $data, $form->fields, $field);
            if ($field->column instanceof RelatedColumn || $field->afterStateUpdated !== null || FieldOptions::offers($field)) {
                $this->check->problems[] = "{$name} asks the panel for more while a guest fills it in, which this page doesn't answer: give it its choices and keep it from running anything.";
            }
        }
        $names = array_map(fn (Field $field): string => $field->name(), $form->fields);
        if ($resource->page instanceof Registration) {
            $taken = array_intersect(['password', 'password_confirmation'], $names);
            if ($taken !== []) {
                $this->check->problems[] = "{$at} has [".implode('] and [', $taken).'], which the panel asks for itself below the form.';
            }
        }
        $isLogin = $resource->page instanceof Login;
        $missing = array_diff(match (true) {
            $isLogin => [$resource->page::loginField(), 'password'],
            $resource->page instanceof Registration => [$resource->page::loginField()],
            default => [],
        }, $names);
        if ($missing !== []) {
            $this->check->problems[] = "{$at} has no field [".implode('], [', $missing).'], which the panel logs users in with.';
        }
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", InputClass::problems($data, $form->fields, isMounted: $isLogin)));
    }

    private function customPage(CustomPage $page): void
    {
        $at = $page::class;
        if (trim($page->component()) === '' || str_starts_with($page->component(), 'Halogen/')) {
            $this->check->problems[] = "{$at}::component() names [{$page->component()}]. Give the name that the host registers its component under, outside `Halogen/`.";
        } else {
            $this->check->components[] = ["{$at}::component()", $page->component(), true, []];
        }
        foreach ($page->handlers() as $name => $handler) {
            if (preg_match('/^[a-z0-9]+(?:-[a-z0-9]+)*$/D', (string) $name) !== 1 || $name === 'actions') {
                $this->check->problems[] = "{$at}::handlers(): [{$name}] is no place under the page: name it in kebab case, and not `actions`.";
            }
            if (! method_exists($handler, '__invoke')) {
                $this->check->problems[] = "{$at}::handlers(): {$handler} has no __invoke().";
            }
        }
    }

    /**
     * Refuses what a page with a value in its slug can't have: an item leads to none of its values, and a job and an upload
     * name the page alone.
     *
     * @param  list<BoundAction>  $actions
     */
    private function values(PageResource $resource, CustomPage $page, array $actions): void
    {
        $at = $page::class;
        $names = $resource->address()->names();
        foreach (array_diff(array_keys($page->where()), $names) as $unknown) {
            $this->check->problems[] = "{$at}::where() names [{$unknown}], which the slug [{$page->slug()}] doesn't hold.";
        }
        if ($names === []) {
            if ($resource->givesRecord()) {
                $this->check->problems[] = "{$at}::abilityRecord() is for a page whose slug holds a value, such as providers/{id}. Remove it, or give the slug one.";
            }

            return;
        }
        foreach (array_keys(array_filter([
            'navigationIcon()' => $page->navigationIcon() !== null,
            'navigationActiveIcon()' => $page->navigationActiveIcon() !== null,
            'navigationGroup()' => $page->navigationGroup() !== null,
            'navigationSort()' => $page->navigationSort() !== null,
            'navigationParentItem()' => $page->navigationParentItem() !== null,
            'navigationLabel()' => (new ReflectionMethod($page, 'navigationLabel'))->class !== PanelPage::class,
            'navigationBadge()' => $page instanceof HasNavigationBadge,
        ])) as $method) {
            $this->check->problems[] = "{$at}::{$method} is of an item, and a page with a value in its slug has none. Remove it.";
        }
        foreach ($actions as $action) {
            foreach ([$action, ...$action->footers] as $one) {
                if ($one->own()?->isQueued) {
                    $this->check->problems[] = "{$at}::headerActions(): [{$one->name}] runs on the queue, whose job has none of the values of the page's URL. Dispatch a job of your own from handle().";
                }
                if (array_any(iterator_to_array(FormTree::declared($one->fields)), fn (Field $field): bool => $field instanceof TakesUploads && $field->takesFiles())) {
                    $this->check->problems[] = "{$at}::headerActions(): [{$one->name}] uploads a file, which names a page and none of the values of its URL. Take the file on another page.";
                }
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
            $this->check->problems[] = "{$at}: ".MisplacedColumn::reason($error);

            return;
        }
        if (array_any($counts, fn (int $count): bool => $count < 1 || $count > 255)) {
            $this->check->problems[] = "{$at}::columns() has a grid of ".implode(', ', $counts).' columns: give 1 to 255.';
        }
        $own = "{$at}::filtersForm()";
        $this->check->forms->form($own, $resource, $form, isPage: false, isModal: true);
        foreach ($form->fields as $field) {
            $this->check->fields->input($resource, "{$own}: ".class_basename($field)." [{$field->name()}]", $page->filters(), $form->fields, $field);
            if ($field->afterStateUpdated !== null) {
                $this->check->problems[] = "{$own}: [{$field->name()}] runs afterStateUpdated(), and filters are in the page's URL alone.";
            }
            if ($field instanceof FileUpload) {
                $this->check->problems[] = "{$own}: [{$field->name()}] uploads a file, and filters are in the page's URL alone.";
            }
        }
        $problems = InputClass::problems($page->filters(), $form->fields);
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$own}: {$problem}", $problems));
        if ($problems === []) {
            try {
                InputClass::make($page->filters(), DashboardFilters::defaults($form->fields));
            } catch (LogicException) {
                $this->check->problems[] = "{$own}: {$page->filters()} takes a value that its field has no default for, and the page opens without one. Let it be null, or give it a default.";
            }
        }
        $this->check->widgets->widgets("{$at}::widgets()", [...$widgets, ...$resource->panelWidgets()], null);
        $this->check->widgets->placedAnywhere("{$at}::widgets()", $widgets);
        if ($this->check->panel !== null && ! DashboardLayouts::has($this->check->panel, $page)) {
            $this->check->widgets->shownByDefault("{$at}::widgets()", $resource->widgets(), 'a dashboard with layouts, on a panel with `dashboardLayouts()`');
        }
        $added = array_map(fn (Placement $placed): string => $placed->widget, $resource->added);
        foreach (array_diff($page->withoutPanelWidgets(), $added) as $unknown) {
            $this->check->problems[] = "{$at}::withoutPanelWidgets() leaves out ".class_basename($unknown).", which the panel's widgets() don't add to this page.";
        }
    }

    /** @param Page<*> $page */
    private function pageWidgets(PageResource $resource, Page $page, bool $takesRecord): void
    {
        $at = $resource->declaredClass();
        try {
            $widgets = WidgetProps::placed([...$page->headerWidgets(), ...$page->footerWidgets()]);
        } catch (InvalidArgumentException $error) {
            $this->check->problems[] = "{$at}: {$error->getMessage()}";

            return;
        }
        $this->check->widgets->widgets($at, $widgets, $takesRecord ? $resource->parentResource()?->model() : null, isOfRecord: $takesRecord);
        $this->check->widgets->placedAnywhere($at, $widgets);
        $this->check->widgets->shownByDefault($at, $widgets, 'a dashboard');
    }

    /** @param Page<*> $page */
    private function pageTable(PageResource $resource, Page $page): void
    {
        try {
            $source = $resource->source();
            $problems = $source?->problems() ?? [];
        } catch (TypeError|BindingResolutionException $error) {
            $this->check->problems[] = $page::class.'::table(): '.MisplacedColumn::reason($error);

            return;
        }
        if ($source === null) {
            return;
        }
        array_push($this->check->problems, ...array_map(fn (string $problem): string => $source->source::class.": {$problem}", $problems));
        // The rows have no table whose columns to check.
        [$readsTables, $this->check->readsTables] = [$this->check->readsTables, false];
        $this->check->fields->each($source, 'table', fn (): array => [...($table = $source->resolveTable())->columns, ...$table->filters]);
        $this->check->tables->list($source);
        $this->check->readsTables = $readsTables;
    }

    /**
     * @param  Page<*>|RecordPage<*, *>  $page
     * @param  class-string<Model>|null  $model
     */
    private function hostMethods(Page|RecordPage $page, ?string $model): void
    {
        $data = $page->data();
        $record = $page instanceof RecordPage && $model !== null ? [Str::camel(class_basename($model)) => $model] : [];
        $methods = array_filter([
            $page instanceof RecordPage ? new HostMethod('mount', 'the page', $record, $data) : null,
            $page instanceof RecordPage && method_exists($page, 'heading') ? new HostMethod('heading', 'the page', [...$record, 'data' => $data], 'string') : null,
            $page instanceof FormPage || $page instanceof RecordFormPage ? new HostMethod('submit', 'a save', [...$record, 'data' => $data], Notification::class) : null,
            $page instanceof FormPage && method_exists($page, 'redirectUrl') ? new HostMethod('redirectUrl', 'a save', ['data' => $data], 'string') : null,
        ]);
        foreach ($methods as $method) {
            $problem = $method->problem($page);
            if ($problem !== null) {
                $this->check->problems[] = $page::class." {$problem}";
            }
        }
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
            $this->check->problems[] = "{$at}: ".MisplacedColumn::reason($error);

            return;
        }
        $this->pageWidgets($resource, $page, $takesRecord);
        $this->pageTable($resource, $page);
        $isSaved = $page instanceof FormPage;
        if ($page instanceof FormPage && $page->submitAbility() !== null) {
            $this->check->abilities->ability($resource->declaredClass().'::submitAbility()', AbilityProblems::gated($resource), $page->submitAbility(), takesRecord: $takesRecord);
        }
        $this->hostMethods($page instanceof OfRecord ? $page->declared() : $page, $resource->parentResource()?->model());
        $this->check->forms->form($at, $resource, $form, isPage: $isSaved, isModal: true);
        foreach ($form->fields as $field) {
            $this->check->fields->input($resource, "{$at}: ".DeclarationCheck::kindOf($field)." [{$field->name()}]", $data, $form->fields, $field);
            if (! $isSaved && $field->afterStateUpdated !== null) {
                $this->check->problems[] = "{$at}: [{$field->name()}] runs afterStateUpdated(), and the page saves nothing. Extend FormPage.";
            }
            if ($isSaved && $takesRecord && $field->afterStateUpdated !== null) {
                $this->check->problems[] = "{$at}: [{$field->name()}] runs afterStateUpdated(), which a record's page has no place for. Work it out in submit(), or use an expression.";
            }
            if (! $isSaved && $field instanceof FileUpload) {
                $this->check->problems[] = "{$at}: [{$field->name()}] uploads a file, and the page saves nothing. Extend FormPage.";
            }
        }
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", InputClass::problems($data, $form->fields, isMounted: (new ReflectionMethod($page, 'mount'))->class !== Page::class)));
    }
}
