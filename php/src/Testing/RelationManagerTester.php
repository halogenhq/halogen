<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Action\ActionKind;
use Halogen\Action\AssociateAction;
use Halogen\Action\AttachAction;
use Halogen\Action\BuiltinAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\LinkAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Http\ResourceActions;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

/** The records that a relation manager relates to one record, with what its table and its modals do. */
final class RelationManagerTester
{
    use QueriesTable;

    /**
     * @internal
     *
     * @param  \Halogen\Resource<Model>  $resource  The one of the owner.
     */
    public function __construct(private readonly PanelTester $panel, private readonly Resource $resource, private readonly RegisteredManager $manager, private readonly string $owner) {}

    /** The edit page of the owner with the manager's tab open, or the manager's own page. */
    public function page(): HalogenPage
    {
        return $this->panel->get($this->from());
    }

    public function table(): RelatedTable
    {
        return $this->page()->relationManager($this->manager->name);
    }

    /** The table of the owner's View page, which reads alone. */
    public function viewTable(): RelatedTable
    {
        return $this->panel->get($this->owner.'?'.$this->asked())->relationManager($this->manager->name);
    }

    /** @param array<string, mixed> $values */
    public function store(array $values): PanelResponse
    {
        return $this->panel->write('POST', $this->path(), $values, $this->from());
    }

    /**
     * What the Edit modal of a related record starts with.
     *
     * @return TestResponse<Response>
     */
    public function edit(Model|int|string $record): TestResponse
    {
        return $this->panel->fetch($this->path(WireNames::segment($record)));
    }

    /**
     * @param  array<string, mixed>  $values
     * @param  string  $version  The version of the record that the user opened, which the modal's `record` holds as `$version`. Any by default.
     */
    public function update(Model|int|string $record, array $values, string $version = '*'): PanelResponse
    {
        return $this->panel->write('PATCH', $this->path(WireNames::segment($record)), $values, $this->from(), $version);
    }

    /**
     * Attaches the records.
     *
     * @param  array<Model|int|string>  $records
     * @param  array<string, mixed>  $row  What each row of the join table holds.
     */
    public function attach(array $records, array $row = []): PanelResponse
    {
        return $this->link(AttachAction::class, $records, $row);
    }

    /** @param array<Model|int|string> $records */
    public function associate(array $records): PanelResponse
    {
        return $this->link(AssociateAction::class, $records, []);
    }

    /**
     * The records that Attach or Associate offers.
     *
     * @param  class-string<LinkAction>  $action
     * @return TestResponse<Response>
     */
    public function linkable(string $action, string $search = ''): TestResponse
    {
        return $this->panel->fetch($this->path('actions/'.WireNames::action($action).'/fields/records/options?'.http_build_query(['search' => $search])));
    }

    /**
     * What a live field's change sets in the form of the modal.
     *
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|string  $field
     * @param  array<string, mixed>  $state
     * @return TestResponse<Response>
     */
    public function formState(Column|RelatedColumn|string $field, array $state, Model|int|string|null $record = null): TestResponse
    {
        return $this->panel->post($this->path('form-state'), ['action' => $record === null ? 'create' : 'update', 'field' => WireNames::column($field), 'state' => (object) $state, ...($record === null ? [] : ['key' => WireNames::key($record)])]);
    }

    /**
     * @param  class-string<HasDefinition<*, *>|BuiltinAction>|string  $action  Detach and Dissociate too.
     * @param  array<string, mixed>  $input
     * @param  string  $version  The version of the record that the user saw, which the action's state in `recordActions` holds. Any by default.
     */
    public function callAction(string $action, Model|int|string $record, array $input = [], string $version = '*'): PanelResponse
    {
        $answer = $this->panel->write('POST', $this->path(WireNames::segment($record).'/actions/'.WireNames::action($action)), $input, $this->from(), $version);

        return $this->ran($answer, $action, ActionKind::Record, 'on a record: add it to recordActions()');
    }

    /**
     * @param  class-string<HasDefinition<*, *>|BuiltinAction>|string  $action
     * @param  array<Model|int|string>  $records
     * @param  array<string, mixed>  $input
     * @param  array<string>  $versions  Those of the records that the table showed, by key, which `recordVersions` holds. Any for the others.
     */
    public function callBulkAction(string $action, array $records, array $input = [], array $versions = []): PanelResponse
    {
        $answer = $this->panel->write('POST', $this->path('bulk-actions/'.WireNames::action($action)), WireNames::selection($records, $versions, $input), $this->from());

        return $this->ran($answer, $action, ActionKind::Bulk, 'on a selection: add it to toolbarActions()');
    }

    private function ran(PanelResponse $answer, string $action, ActionKind $kind, string $place): PanelResponse
    {
        return $this->panel->ran($answer, $action, $kind, "{$this->manager->declaredClass()} places no action {$action} {$place}.", fn (ResourceActions $actions): iterable => $actions->all(app(RelationManagers::class)->bind($this->resource, $this->manager, new ($this->manager->owner), 'update')));
    }

    /**
     * @param  class-string<LinkAction>  $action
     * @param  array<Model|int|string>  $records
     * @param  array<string, mixed>  $row
     */
    private function link(string $action, array $records, array $row): PanelResponse
    {
        // A select sends the keys that relate the records, where a URL has their route keys.
        $keys = array_map(WireNames::option(...), array_values($records));

        return $this->panel->write('POST', $this->path('actions/'.WireNames::action($action)), [...$row, 'records' => $keys], $this->from());
    }

    private function path(string $path = ''): string
    {
        return "{$this->owner}/relations/{$this->manager->name}".($path === '' ? '' : "/{$path}");
    }

    private function from(): string
    {
        return "{$this->owner}/".($this->manager->isPage ? $this->manager->slug() : 'edit').'?'.$this->asked();
    }

    private function asked(): string
    {
        return http_build_query([...($this->manager->isPage ? [] : ['relation' => $this->manager->name]), $this->manager->name => $this->query]);
    }
}
