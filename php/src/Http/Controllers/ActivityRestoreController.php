<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\ActivityLog\ActivityReader;
use Halogen\ActivityLog\ActivityRecorder;
use Halogen\ActivityLog\ActivityRestore;
use Halogen\Http\Catalog;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordVersion;
use Halogen\Http\RecordWriter;
use Halogen\Http\ResourceAccess;
use Halogen\Http\StaleRecord;
use Halogen\I18n\Translations;
use Halogen\Icons\IconDrawings;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\ActivityChange;
use Halogen\Schema\ActivityRestorePreview;
use Halogen\Schema\Status;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;

/**
 * Puts back the earlier values that an entry of the activity log keeps, through the record's form.
 *
 * @internal
 */
final readonly class ActivityRestoreController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        private PanelResources $resources,
        private ResourceAccess $access,
        private ActivityReader $reader,
        private ActivityRecorder $recorder,
        private RecordForm $form,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    /** What the restore of the entry, or of the field that the query names, would change. */
    public function show(Request $request, string $record, string $entry): JsonResponse
    {
        [$found, $restore, $source] = $this->open($record, $entry);
        $field = $request->query('field');
        $values = $restore->values($source, is_string($field) && $field !== '' ? [$field] : null);

        $changes = $this->changes($found, $values);
        $preview = new ActivityRestorePreview($changes, IconDrawings::in($changes) ?? Absent::Property, RecordVersion::of($this->resource, $found) ?? Absent::Property);

        return response()->json($preview)->header('Cache-Control', 'no-store');
    }

    public function store(Request $request, RecordWriter $writer, string $record, string $entry): RedirectResponse
    {
        [$found, $restore, $source] = $this->open($record, $entry);
        $asked = $request->input('fields');
        if (! is_array($asked) || $asked === []) {
            throw ValidationException::withMessages(['fields' => Catalog::current()->message('activity.restore.none')]);
        }
        $values = $restore->values($source, $asked);
        $version = $request->input('version');
        $isCurrent = $version === null || ! RecordVersion::isStale($this->resource, $found, is_scalar($version) ? (string) $version : '');
        if ($isCurrent && $this->changes($found, $values) === []) {
            return $this->back($found, 'nothing', Status::Info);
        }
        try {
            $writer->update($this->resource, $found, [...$values, ...($this->resource->hasVersionCheck() ? ['version' => $version] : [])], restoredFrom: $source->id);
        } catch (StaleRecord) {
            return $this->back($found, 'stale', Status::Danger);
        }

        return $this->back($found, 'restored', Status::Success);
    }

    /**
     * The record that the user may read the history of and update, with one of its entries.
     *
     * @return array{Model, ActivityRestore, ActivityLogEntry}
     */
    private function open(string $record, string $entry): array
    {
        $found = RecordQuery::ofRoute($this->resource, $record, isInTrash: false)->firstOrFail();
        abort_unless($this->reader->reads($this->resource, $found), 403);
        $this->access->authorizeSave($this->resource, $found);
        $source = $this->reader->query()->whereKey($entry)
            ->where('resource', $this->resource->declaredPath())->where('record_key', ActivityReader::text($found->getKey()))->firstOrFail();

        return [$found, ActivityRestore::offered($this->resource, $found, $this->reader->projection($this->resource, $found), $this->access) ?? abort(404), $source];
    }

    /**
     * @param  array<string, mixed>  $values
     * @return list<ActivityChange>
     */
    private function changes(Model $found, array $values): array
    {
        $after = clone $found;
        $after->forceFill(Translations::current()->write($after, $this->resource->resolveForm()->fields, $this->form->validate($values, $this->resource, $found)));

        return $this->reader->changes($this->resource, $this->reader->projection($this->resource, $found), $this->recorder->changes($this->resource, $found, $after));
    }

    private function back(Model $found, string $message, Status $status): RedirectResponse
    {
        Notification::make(Catalog::current()->message("activity.restore.{$message}", ['label' => $this->resource->modelLabel()]))->status($status)->send();

        return redirect()->back(fallback: $this->resources->url($this->resource, $this->resource->hasViewPage() ? 'show' : 'index', $this->resource->hasViewPage() ? $found : null));
    }
}
