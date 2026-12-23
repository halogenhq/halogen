<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Action\BuiltinAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\RecordFormPage;
use Halogen\RecordPage;
use Halogen\RelationManager;
use Halogen\Relations\NestedManager;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Table\Lens;
use Illuminate\Database\Eloquent\Model;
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
        return $this->panel->get($this->path(WireNames::key($record)));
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
     */
    public function savePage(string $page, Model|int|string $record, array $values): PanelResponse
    {
        return $this->panel->write('PATCH', $this->own($page, $record), $values, $this->own($page, $record));
    }

    /** @param array<string, mixed> $values */
    public function store(array $values): PanelResponse
    {
        return $this->panel->write('POST', $this->path(), $values, $this->resource->isSimple() ? $this->path() : $this->path('create'));
    }

    /** @param array<string, mixed> $values */
    public function update(Model|int|string $record, array $values): PanelResponse
    {
        return $this->panel->write('PATCH', $this->path(WireNames::key($record)), $values, $this->form($record));
    }

    /**
     * Saves as the edit page of a resource with `autosave()` does by itself.
     *
     * @param  array<string, mixed>  $values
     */
    public function autosave(Model|int|string $record, array $values): PanelResponse
    {
        return $this->panel->write('PATCH', $this->path(WireNames::key($record)).'?_autosave=1', $values, $this->form($record));
    }

    /**
     * Writes the cell as the list does, from the version that the list showed.
     *
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|string  $column
     */
    public function updateColumn(Column|RelatedColumn|string $column, mixed $value, Model|int|string $record, ?string $version = null): PanelResponse
    {
        return $this->panel->write('PATCH', $this->path(WireNames::key($record).'/columns/'.WireNames::column($column)), ['value' => $value, ...($version === null ? [] : ['version' => $version])], $this->path());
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
     * Validates as the form does while the user types, and writes nothing.
     *
     * @param  array<string, mixed>  $values
     * @param  list<Column<*, mixed>|RelatedColumn<*, mixed>|string>  $only  The fields to validate, or none for all of them.
     */
    public function validate(array $values, Model|int|string|null $record = null, array $only = []): PanelResponse
    {
        return $this->panel->validate($record === null ? 'POST' : 'PATCH', $this->path($record === null ? '' : WireNames::key($record)), $values, array_map(WireNames::column(...), $only));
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
     */
    public function callAction(string $action, Model|int|string $record, array $input = []): PanelResponse
    {
        return $this->panel->write('POST', $this->path(WireNames::key($record).'/actions/'.WireNames::action($action)), $input, $this->list());
    }

    /**
     * An action on no record, such as one of the list's header.
     *
     * @param  class-string<HasDefinition<*, *>>|string  $action
     * @param  array<string, mixed>  $input
     */
    public function callResourceAction(string $action, array $input = []): PanelResponse
    {
        return $this->panel->write('POST', $this->path('actions/'.WireNames::action($action)), $input, $this->list());
    }

    /**
     * @param  class-string<HasDefinition<*, *>|BuiltinAction>|string  $action
     * @param  array<Model|int|string>  $records
     * @param  array<string, mixed>  $input
     */
    public function callBulkAction(string $action, array $records, array $input = []): PanelResponse
    {
        return $this->bulk($action, ['keys' => WireNames::keys($records), 'input' => (object) $input]);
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
     * @return TestResponse<Response>
     */
    public function options(Column|RelatedColumn|string $field, string $search = ''): TestResponse
    {
        return $this->panel->fetch($this->path('fields/'.WireNames::column($field).'/options?'.http_build_query(['search' => $search])));
    }

    /**
     * @param  class-string<RelationManager<*, *>|\Halogen\Resource<*>>  $manager  Or the nested resource that a manager lists.
     * @param  Model|int|string  $owner  The record of this resource whose relation it is.
     */
    public function relationManager(string $manager, Model|int|string $owner): RelationManagerTester
    {
        $found = array_find(app(RelationManagers::class)->of($this->resource), fn (RegisteredManager $one): bool => ($one->manager instanceof NestedManager ? $one->manager->nested : $one->manager) instanceof $manager);

        return new RelationManagerTester($this->panel, $found ?? throw new LogicException($this->resource::class." has no relation manager {$manager}."), $this->path(WireNames::key($owner)));
    }

    /** @return TestResponse<Response> The newest messages of the record's discussion. */
    public function discussion(Model|int|string $record): TestResponse
    {
        return $this->panel->fetch($this->path(WireNames::key($record).'/discussion'));
    }

    /**
     * @param  list<Model|int|string>  $mentions
     * @param  string|null  $replyTo  The ID of the message that this one replies to.
     * @return TestResponse<Response>
     */
    public function postMessage(Model|int|string $record, string $body, array $mentions = [], ?string $replyTo = null): TestResponse
    {
        $keys = array_map(fn (Model|int|string $user): mixed => $user instanceof Model ? $user->getKey() : $user, $mentions);

        return $this->panel->post($this->path(WireNames::key($record).'/discussion'), ['body' => $body, 'mentions' => $keys, 'parentId' => $replyTo]);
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
        return $this->path(WireNames::key($record).'/fields/'.WireNames::column($field).'/collaboration');
    }

    /** @param array<string, mixed> $selection */
    private function bulk(string $action, array $selection): PanelResponse
    {
        return $this->panel->write('POST', $this->list('bulk-actions/'.WireNames::action($action)), $selection, $this->list());
    }

    private function form(Model|int|string $record): string
    {
        $key = WireNames::key($record);

        return $this->path($this->resource->isSimple() ? '?'.http_build_query(['edit' => $key]) : "{$key}/edit");
    }

    /** @param class-string<RecordPage<*, *>> $page */
    private function own(string $page, Model|int|string $record): string
    {
        /** @var RecordPage<Model, Input> $own */
        $own = app()->make($page);

        return $this->path(WireNames::key($record)."/{$own->slug()}");
    }

    private function list(string $path = ''): string
    {
        $lens = $this->resource->lens() === null ? '' : "lenses/{$this->resource->lens()->name}".($path === '' ? '' : '/');

        return $this->path($lens.$path).($this->query === [] ? '' : '?'.http_build_query($this->query));
    }

    private function path(string $path = ''): string
    {
        return $this->resource->path().($path === '' || $path[0] === '?' ? '' : '/').$path;
    }
}
