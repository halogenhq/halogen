<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Closure;
use Halogen\Action\ActionKind;
use Halogen\Action\BuiltinAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Http\ResourceActions;
use Halogen\Imports\CsvRows;
use Halogen\RecordFormPage;
use Halogen\RecordPage;
use Halogen\RelationManager;
use Halogen\Relations\NestedManager;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Schema\TableLayout;
use Halogen\Table\Lens;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\UploadedFile;
use Illuminate\Testing\TestResponse;
use LogicException;
use Symfony\Component\HttpFoundation\Response;

/** The pages, the writes and the actions of one resource. */
final class ResourceTester
{
    use AssertsTenantIsolation;
    use QueriesTable;

    /**
     * @internal
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function __construct(private readonly PanelTester $panel, private readonly Resource $resource) {}

    /** The pages of a nested resource under a parent record. */
    public function under(Model $parent): self
    {
        return new self($this->panel, $this->resource->under($parent));
    }

    /** The resource with the lens's list in place of its own. */
    public function lens(string $name): self
    {
        $lens = array_find($this->resource->resolveLenses(), fn (Lens $lens): bool => $lens->name === $name);

        return new self($this->panel, $this->resource->through($lens ?? throw new LogicException($this->resource::class." has no lens [{$name}].")));
    }

    public function index(): HalogenPage
    {
        return $this->panel->list($this->list());
    }

    /** On a simple resource, the modal of the list. */
    public function create(): HalogenPage
    {
        return $this->panel->get($this->resource->isSimple() ? $this->path('?create=1') : $this->path('create'));
    }

    public function show(Model|int|string $record): HalogenPage
    {
        return $this->panel->get($this->path(WireNames::segment($record)));
    }

    /** On a simple resource, the modal of the list. */
    public function edit(Model|int|string $record): HalogenPage
    {
        return $this->panel->get($this->form($record));
    }

    /**
     * A page of the host's own that `recordSubNavigation()` gives the record.
     *
     * @param  class-string<RecordPage<*, *>>  $page
     */
    public function page(string $page, Model|int|string $record): HalogenPage
    {
        return $this->panel->get($this->own($page, $record));
    }

    /**
     * @param  class-string<RecordFormPage<*, *>>  $page
     * @param  array<string, mixed>  $values
     * @param  string  $version  The version of the record that the user opened, which the page's `record` holds as `$version`. Any by default.
     */
    public function savePage(string $page, Model|int|string $record, array $values, string $version = '*'): PanelResponse
    {
        return $this->panel->write('PATCH', $this->own($page, $record), $values, $this->own($page, $record), $version);
    }

    /** @param array<string, mixed> $values */
    public function store(array $values): PanelResponse
    {
        return $this->panel->write('POST', $this->path(), $values, $this->resource->isSimple() ? $this->path() : $this->path('create'));
    }

    /**
     * @param  array<string, mixed>  $values
     * @param  string  $version  The version of the record that the user opened, which the page's `record` holds as `$version`. Any by default.
     */
    public function update(Model|int|string $record, array $values, string $version = '*'): PanelResponse
    {
        return $this->panel->write('PATCH', $this->path(WireNames::segment($record)), $values, $this->form($record), $version);
    }

    /**
     * Saves as the edit page of a resource with `autosave()` does by itself.
     *
     * @param  array<string, mixed>  $values
     * @param  string  $version  The version of the record that the user opened, which the page's `record` holds as `$version`. Any by default.
     */
    public function autosave(Model|int|string $record, array $values, string $version = '*'): PanelResponse
    {
        return $this->panel->write('PATCH', $this->path(WireNames::segment($record)).'?_autosave=1', $values, $this->form($record), $version);
    }

    /**
     * Writes the cell as the list does.
     *
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|string  $column
     * @param  string  $version  The version of the record that the list showed, which `recordVersions` holds. Any by default.
     */
    public function updateColumn(Column|RelatedColumn|string $column, mixed $value, Model|int|string $record, string $version = '*'): PanelResponse
    {
        return $this->panel->write('PATCH', $this->path(WireNames::segment($record).'/columns/'.WireNames::column($column)), ['value' => $value], $this->path(), $version);
    }

    /**
     * Puts the records of a reorderable list in the order given.
     *
     * @param  list<Model|int|string>  $records
     */
    public function reorder(array $records): PanelResponse
    {
        return $this->panel->write('POST', $this->path('reorderings'), ['keys' => array_map(WireNames::key(...), $records)], $this->path());
    }

    /**
     * Moves a record of a reorderable tree under another, or under none, before one of those there or after them all.
     *
     * @param  string  $version  The version of the record that the list showed, which `recordVersions` holds. Any by default.
     */
    public function move(Model|int|string $record, Model|int|string|null $under = null, Model|int|string|null $before = null, string $version = '*'): PanelResponse
    {
        $key = fn (Model|int|string|null $of): ?string => $of === null ? null : WireNames::key($of);

        return $this->panel->write('POST', $this->path('reorderings'), ['key' => $key($record), 'parent' => $key($under), 'before' => $key($before), 'version' => $version], $this->path());
    }

    /**
     * Validates as the form does while the user types, and writes nothing.
     *
     * @param  array<string, mixed>  $values
     * @param  list<Column<*, mixed>|RelatedColumn<*, mixed>|string>  $only  The fields to validate, or none for all of them.
     */
    public function validate(array $values, Model|int|string|null $record = null, array $only = []): PanelResponse
    {
        return $this->panel->validate($record === null ? 'POST' : 'PATCH', $this->path($record === null ? '' : WireNames::segment($record)), $values, array_map(WireNames::column(...), $only));
    }

    /**
     * What a live field's change sets in the form.
     *
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|string  $field
     * @param  array<string, mixed>  $state  The form's, with the change in it.
     * @return TestResponse<Response>
     */
    public function formState(Column|RelatedColumn|string $field, array $state, Model|int|string|null $record = null): TestResponse
    {
        return $this->panel->post($this->path('form-state'), ['action' => $record === null ? 'create' : 'update', 'field' => WireNames::column($field), 'state' => (object) $state, ...($record === null ? [] : ['key' => WireNames::key($record)])]);
    }

    /**
     * @param  class-string<HasDefinition<*, *>|BuiltinAction>|string  $action
     * @param  array<string, mixed>  $input  What the user enters in its modal.
     * @param  string  $version  The version of the record that the user saw, which the action's state in `recordActions` holds. Any by default.
     */
    public function callAction(string $action, Model|int|string $record, array $input = [], string $version = '*'): PanelResponse
    {
        $answer = $this->panel->write('POST', $this->path(WireNames::segment($record).'/actions/'.WireNames::action($action)), $input, $this->list(), $version);

        return $this->ran($answer, $action, ActionKind::Record, 'on a record: add it to recordActions(), viewHeaderActions(), editHeaderActions() or the headerActions() of a record page');
    }

    /**
     * What the modal of an action shows of the record as it opens, such as the `fill` of its form.
     *
     * @param  class-string<HasDefinition<*, *>|BuiltinAction>|string  $action
     * @return TestResponse<Response>
     */
    public function actionModal(string $action, Model|int|string $record): TestResponse
    {
        return $this->panel->fetch($this->path(WireNames::segment($record).'/action-modal?'.http_build_query(['action' => WireNames::action($action)])));
    }

    /**
     * What the modal of an action in the footer of another's modal shows as it opens.
     *
     * @param  class-string<HasDefinition<*, *>>|string  $parent
     * @param  class-string<HasDefinition<*, *>>|string  $action
     * @param  array<string, mixed>  $input  What the user entered in the modal of the parent.
     * @return TestResponse<Response>
     */
    public function footerActionModal(string $parent, string $action, Model|int|string $record, array $input = []): TestResponse
    {
        $query = ['action' => WireNames::footer($parent, $action), 'input' => json_encode((object) $input, JSON_THROW_ON_ERROR)];

        return $this->panel->fetch($this->path(WireNames::segment($record).'/action-modal?'.http_build_query($query)));
    }

    /**
     * @param  class-string<HasDefinition<*, *>>|string  $parent
     * @param  class-string<HasDefinition<*, *>>|string  $action
     * @param  array<string, mixed>  $input  What the user enters in the action's own modal.
     * @param  string  $version  As of `callAction()`.
     */
    public function callFooterAction(string $parent, string $action, Model|int|string $record, array $input = [], string $version = '*'): PanelResponse
    {
        return $this->callAction(WireNames::footer($parent, $action), $record, $input, $version);
    }

    /**
     * Runs an action beside a field, which changes the open form and saves nothing. The answer holds the fields that it set in
     * `state`, and its message in `notification`.
     *
     * @param  class-string<HasDefinition<*, *>>|string  $action
     * @param  array<string, mixed>  $state  The form's.
     * @param  Model|int|string|null  $record  The record that the form edits, or none for the create form.
     * @param  array<string, mixed>  $input  What the user enters in its modal.
     * @return TestResponse<Response>
     */
    public function callFormAction(string $action, array $state = [], Model|int|string|null $record = null, array $input = []): TestResponse
    {
        return $this->panel->post($this->path('form-actions/'.WireNames::action($action)), ['action' => $record === null ? 'create' : 'update', 'state' => (object) $state, 'input' => (object) $input, ...($record === null ? [] : ['key' => WireNames::key($record)])]);
    }

    /**
     * An action on no record, such as one of the list's header.
     *
     * @param  class-string<HasDefinition<*, *>>|string  $action
     * @param  array<string, mixed>  $input
     */
    public function callResourceAction(string $action, array $input = []): PanelResponse
    {
        $answer = $this->panel->write('POST', $this->path('actions/'.WireNames::action($action)), $input, $this->list());

        return $this->ran($answer, $action, ActionKind::Resource, 'above its list: add it to indexHeaderActions() or toolbarActions()');
    }

    /**
     * @param  class-string<HasDefinition<*, *>|BuiltinAction>|string  $action
     * @param  array<Model|int|string>  $records
     * @param  array<string, mixed>  $input
     * @param  array<string>  $versions  Those of the records that the list showed, by key, which `recordVersions` holds. Any for the others.
     */
    public function callBulkAction(string $action, array $records, array $input = [], array $versions = []): PanelResponse
    {
        return $this->bulk($action, WireNames::selection($records, $versions, $input));
    }

    /**
     * Runs the action on every record that the search, the filters and the tab match, but the ones that the user unticked.
     *
     * @param  class-string<HasDefinition<*, *>|BuiltinAction>|string  $action
     * @param  array<string, mixed>  $input
     * @param  array<Model|int|string>  $except
     */
    public function callBulkActionOnMatching(string $action, array $input = [], array $except = []): PanelResponse
    {
        return $this->bulk($action, ['all' => true, 'except' => WireNames::keys($except), 'input' => (object) $input]);
    }

    /**
     * The options of a select of the form.
     *
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|string  $field
     * @param  Model|int|string|null  $record  The record that the form edits, or none for the create form.
     * @return TestResponse<Response>
     */
    public function options(Column|RelatedColumn|string $field, string $search = '', Model|int|string|null $record = null): TestResponse
    {
        $query = http_build_query(['search' => $search, 'record' => $record === null ? null : WireNames::key($record)]);

        return $this->panel->fetch($this->path('fields/'.WireNames::column($field).'/options?'.$query));
    }

    /**
     * @param  class-string<RelationManager<*, *>|\Halogen\Resource<*>>  $manager  Or the nested resource that a manager lists.
     * @param  Model|int|string  $owner  The record of this resource whose relation it is.
     */
    public function relationManager(string $manager, Model|int|string $owner): RelationManagerTester
    {
        $found = array_find(app(RelationManagers::class)->of($this->resource), fn (RegisteredManager $one): bool => ($one->manager instanceof NestedManager ? $one->manager->nested : $one->manager) instanceof $manager);

        return new RelationManagerTester($this->panel, $this->resource, $found ?? throw new LogicException($this->resource::class." has no relation manager {$manager}."), $this->path(WireNames::segment($owner)));
    }

    /**
     * The file that the export dialog leads to, of what the list's search, filters, sort and tab match.
     *
     * @param  list<Column<*, mixed>|RelatedColumn<*, mixed>|string>  $columns  Those that the dialog starts with, unless given.
     * @param  array<Model|int|string>  $records  The ticked records, or none for all.
     * @param  array<Model|int|string>  $except  Those that the user unticked.
     * @param  array<string, mixed>  $options  What the user chooses in the dialog's own fields.
     * @return TestResponse<Response>
     */
    public function export(array $columns = [], array $records = [], array $except = [], ?string $format = null, array $options = []): TestResponse
    {
        $answer = $this->panel->write('POST', $this->path($this->prefixed('exports')), [
            'query' => http_build_query($this->query),
            ...($columns === [] ? [] : ['columns' => array_map(WireNames::column(...), $columns)]),
            ...($records === [] ? [] : ['keys' => WireNames::keys($records)]),
            'except' => WireNames::keys($except),
            'format' => $format,
            'options' => $options,
        ], $this->list());
        $file = $answer->headers->get('X-Inertia-Location');

        return $file === null ? $answer : $this->panel->visit($file);
    }

    /**
     * The rows of the CSV file that the export writes, the header first.
     *
     * @param  list<Column<*, mixed>|RelatedColumn<*, mixed>|string>  $columns
     * @param  array<Model|int|string>  $records
     * @param  array<Model|int|string>  $except
     * @param  array<string, mixed>  $options
     * @return list<list<string>>
     */
    public function exportRows(array $columns = [], array $records = [], array $except = [], array $options = []): array
    {
        $file = $this->export($columns, $records, $except, 'csv', $options)->assertOk()->assertDownload();

        return iterator_to_array(CsvRows::of($file->streamedContent(), 0, PHP_INT_MAX), false);
    }

    /**
     * Uploads a file to the import, whose rows the queue writes.
     *
     * @param  string  $contents  Those of a CSV file or a workbook.
     * @param  array<string, string>  $mapping  The header that each of the import's columns reads. A column reads that of its own name or label unless given.
     * @param  array<string, mixed>  $options  What the user chooses in the dialog's own fields.
     */
    public function import(string $contents, array $mapping = [], array $options = []): PanelResponse
    {
        return $this->panel->write('POST', $this->path($this->prefixed('imports')), [
            'file' => UploadedFile::fake()->createWithContent('import', $contents),
            ...($mapping === [] ? [] : ['mapping' => $mapping]),
            ...($options === [] ? [] : ['options' => json_encode($options, JSON_THROW_ON_ERROR)]),
        ], $this->list());
    }

    /**
     * Saves the list's search, filters, sort and tab as one of the user's views, as the dialog of the Views menu does. A
     * layout of the columns may go with them.
     */
    public function saveView(string $name, ?TableLayout $layout = null, bool $isShared = false, bool $isDefault = false): PanelResponse
    {
        return $this->panel->write('POST', $this->path('saved-views'), [
            'name' => $name,
            'query' => http_build_query($this->query),
            'layout' => self::layout($layout),
            'shared' => $isShared,
            'isDefault' => $isDefault,
        ], $this->path());
    }

    /**
     * Changes one of the user's views. Another user's isn't found, even a shared one.
     *
     * @param  array{name?: string, query?: string, layout?: TableLayout|null, shared?: bool, isDefault?: bool}  $changes
     */
    public function updateView(string $id, array $changes): PanelResponse
    {
        return $this->panel->write('PATCH', $this->path("saved-views/{$id}"), isset($changes['layout']) ? [...$changes, 'layout' => self::layout($changes['layout'])] : $changes, $this->path());
    }

    public function deleteView(string $id): PanelResponse
    {
        return $this->panel->write('DELETE', $this->path("saved-views/{$id}"), [], $this->path());
    }

    /** @return array<mixed>|null As the browser sends it. */
    private static function layout(?TableLayout $layout): ?array
    {
        /** @var array<mixed>|null */
        return json_decode(json_encode($layout, JSON_THROW_ON_ERROR), associative: true);
    }

    /**
     * Opens the list with each sort, filter and tab, then its pages, saves a record that the factory makes, deletes it and
     * creates it again, as a user whom the policy allows all of it. Each of the refused users is denied something, and gets
     * nothing of that done.
     *
     * @param  Closure(): Model  $factory  Creates a record of the resource, under the parent record of a nested one.
     * @param  list<Authenticatable>  $refusing
     */
    public function assertWorks(Authenticatable $user, Closure $factory, array $refusing = []): void
    {
        (new SmokeTest($this, $this->panel, $this->resource))->run($user, $factory, $refusing);
    }

    /**
     * Compares the form and the table that the user sees with those in `tests/snapshots`, as `posts.admin.json` for the
     * name `admin`. A file that differs is written again, and the assertion fails, so that the change is reviewed. A missing one is
     * written, and fails where `CI` is set.
     */
    public function assertSchemaSnapshot(string $name): void
    {
        SchemaSnapshot::assert($this->resource, $this->index(), $name);
    }

    private function prefixed(string $path): string
    {
        $lens = $this->resource->lens();

        return $lens === null ? $path : "lenses/{$lens->name}/{$path}";
    }

    /** @return TestResponse<Response> The newest messages of the record's discussion. */
    public function discussion(Model|int|string $record): TestResponse
    {
        return $this->panel->fetch($this->path(WireNames::segment($record).'/discussion'));
    }

    /**
     * @param  list<Model|int|string>  $mentions
     * @param  string|null  $replyTo  The ID of the message that this one replies to.
     * @param  bool  $asksAssistant  Whether the assistant answers it, as after a mention of it.
     * @return TestResponse<Response>
     */
    public function postMessage(Model|int|string $record, string $body, array $mentions = [], ?string $replyTo = null, bool $asksAssistant = false): TestResponse
    {
        $keys = array_map(fn (Model|int|string $user): mixed => $user instanceof Model ? $user->getKey() : $user, $mentions);

        return $this->panel->post($this->path(WireNames::segment($record).'/discussion'), ['body' => $body, 'mentions' => $keys, 'parentId' => $replyTo, ...$asksAssistant ? ['asksAssistant' => true] : []]);
    }

    /**
     * Has the assistant try again, as the user whom it failed to answer.
     *
     * @param  string  $answer  The ID of the answer that failed.
     * @return TestResponse<Response>
     */
    public function askAgain(Model|int|string $record, string $answer): TestResponse
    {
        return $this->panel->post($this->path(WireNames::segment($record)."/discussion/{$answer}/answer"), []);
    }

    /**
     * Deletes a message, or stops an answer that runs.
     *
     * @return TestResponse<Response>
     */
    public function deleteMessage(Model|int|string $record, string $message): TestResponse
    {
        return $this->panel->delete($this->path(WireNames::segment($record)."/discussion/{$message}"));
    }

    /**
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|string  $field
     * @return TestResponse<Response> The draft of a collaborative field, as a browser that opens the form fetches it.
     */
    public function draft(Model|int|string $record, Column|RelatedColumn|string $field): TestResponse
    {
        return $this->panel->fetch($this->document($record, $field));
    }

    /**
     * Sends an edit of a collaborative field, as the browser of one of its editors does.
     *
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|string  $field
     * @param  string  $update  The bytes of a Yjs update.
     * @param  bool  $isInitial  Whether it starts the draft from the field's saved value.
     * @return TestResponse<Response>
     */
    public function syncDraft(Model|int|string $record, Column|RelatedColumn|string $field, string $update, bool $isInitial = false): TestResponse
    {
        return $this->panel->post($this->document($record, $field), ['update' => base64_encode($update), 'initial' => $isInitial]);
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $field */
    private function document(Model|int|string $record, Column|RelatedColumn|string $field): string
    {
        return $this->path(WireNames::segment($record).'/fields/'.WireNames::column($field).'/collaboration');
    }

    /** @param array<string, mixed> $selection */
    private function bulk(string $action, array $selection): PanelResponse
    {
        $answer = $this->panel->write('POST', $this->list('bulk-actions/'.WireNames::action($action)), $selection, $this->list());

        return $this->ran($answer, $action, ActionKind::Bulk, 'on a selection: add it to toolbarActions()');
    }

    private function ran(PanelResponse $answer, string $action, ActionKind $kind, string $place): PanelResponse
    {
        return $this->panel->ran($answer, $action, $kind, $this->resource::class." places no action {$action} {$place}.", fn (ResourceActions $actions): iterable => $actions->all($this->resource));
    }

    private function form(Model|int|string $record): string
    {
        return $this->path($this->resource->isSimple() ? '?'.http_build_query(['edit' => WireNames::key($record)]) : WireNames::segment($record).'/edit');
    }

    /** @param class-string<RecordPage<*, *>> $page */
    private function own(string $page, Model|int|string $record): string
    {
        /** @var RecordPage<Model, Input> $own */
        $own = app()->make($page);

        return $this->path(WireNames::segment($record)."/{$own->slug()}");
    }

    private function list(string $path = ''): string
    {
        return $this->path(rtrim($this->prefixed($path), '/')).($this->query === [] ? '' : '?'.http_build_query($this->query));
    }

    private function path(string $path = ''): string
    {
        return $this->resource->path().($path === '' || $path[0] === '?' ? '' : '/').$path;
    }
}
