<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Action\ActionGroup;
use Halogen\Action\CreateAction;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;
use Halogen\Files\RecordFiles;
use Halogen\Http\ActionSchema;
use Halogen\Http\Catalog;
use Halogen\Http\RecordEntries;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordSave;
use Halogen\Http\RecordValues;
use Halogen\Http\RecordViews;
use Halogen\Http\RecordWriter;
use Halogen\Http\ResourceAccess;
use Halogen\Http\StaleRecord;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Schema\Operation;
use Halogen\Schema\Status;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;
use LogicException;

/**
 * The modal in which a relation manager creates, edits or shows a related record.
 *
 * @internal
 */
final readonly class RelationManagerController
{
    private ManagedResource $resource;

    public function __construct(
        private PanelResources $resources,
        private ResourceAccess $access,
        private RecordForm $form,
        private RecordValues $values,
        private RecordWriter $writer,
        private RecordEntries $entries,
        private ActionSchema $schema,
        private RecordFiles $files,
        #[RouteParameter('resource')] string $resource,
    ) {
        $managed = $resources->get($resource);
        $this->resource = $managed instanceof ManagedResource ? $managed : throw new LogicException("{$resource} relates no records.");
    }

    public function store(Request $request, RecordSave $save): RedirectResponse
    {
        $create = ActionGroup::within($this->resource->indexHeaderActions(), CreateAction::class)[0] ?? null;
        $record = $this->writer->create($this->resource, fn (): array => $this->form->validate($request->all(), $this->resource, $save->record, button: $save->button), write: $create?->write);
        $this->resource->createdNotification($record, self::notification('resources.created'))?->send();

        return $this->back();
    }

    /** The record as the form starts with it, or as the View action shows it. */
    public function edit(Request $request, string $record, RecordViews $views): JsonResponse
    {
        $found = RecordQuery::ofRoute($this->resource, $record)->firstOrFail();
        $isViewing = $request->query('operation') === 'view';
        $this->access->authorize($this->resource, $isViewing ? 'view' : 'update', $found);
        abort_unless($this->resource->offers($isViewing ? ViewAction::class : EditAction::class, $found), 403);
        $viewed = $isViewing ? $this->resource->viewedResource() : null;
        if ($viewed !== null) {
            return response()->json($views->of($viewed, $found))->header('Cache-Control', 'no-store');
        }
        $fields = $this->form->fields($this->resource, $found);
        $form = $this->resource->resolveForm();
        $operation = $isViewing ? Operation::View : Operation::Edit;
        $entries = $this->entries->form($this->resource, $form->entries(), $found, $operation);
        $shown = $isViewing ? null : $this->schema->editForm($this->resource, $fields, $found);

        $values = $this->values->form($this->resource, $found, $fields, $entries->values->entries, $operation);

        return response()->json([
            'record' => $values,
            ...$this->files->ofForm($this->resource, $found, $fields, $values->attributes),
            'optionLabels' => $this->form->optionLabels($fields, $found, $operation),
            ...($shown?->isLocked === true ? ['lockedForm' => $form->toSchema($shown)] : []),
        ])->header('Cache-Control', 'no-store');
    }

    public function update(Request $request, RecordSave $save): RedirectResponse
    {
        try {
            $edit = ActionGroup::within($this->resource->resolveTable()->recordActions, EditAction::class)[0] ?? null;
            $record = $this->writer->update($this->resource, $save->updated(), $request->all(), write: $edit?->write, isWhole: true, button: $save->button);
        } catch (StaleRecord $stale) {
            Inertia::flash('conflict', json_decode((string) json_encode($stale->conflict, JSON_THROW_ON_ERROR), true));

            return $this->back();
        }
        $this->resource->savedNotification($record, self::notification('resources.saved'))?->send();

        return $this->back();
    }

    private static function notification(string $message): Notification
    {
        return Notification::make(Catalog::current()->message($message))->status(Status::Success);
    }

    private function back(): RedirectResponse
    {
        return redirect()->back(fallback: $this->resources->url($this->resource, 'index'));
    }
}
