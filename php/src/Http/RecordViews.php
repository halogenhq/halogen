<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Files\RecordFiles;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\EntryStates;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\RecordView;
use Illuminate\Database\Eloquent\Model;

/**
 * What a record's View page shows, for a modal or a screen.
 *
 * @internal
 */
final readonly class RecordViews
{
    public function __construct(
        private RecordEntries $entries,
        private RecordValues $values,
        private RecordForm $form,
        private RecordFiles $files,
        private ResourceSchema $schema,
        private ResourceAccess $access,
        private ActionSchema $actionSchema,
        private ListTables $tables,
    ) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Model  $record  One that the user may view.
     */
    public function of(Resource $resource, Model $record): RecordView
    {
        $infolist = $resource->resolveInfolist();
        if ($infolist !== null) {
            $viewed = $this->entries->infolist($resource, $infolist, $record);
            $lazy = array_map(fn (string $section): EntryStates => $this->entries->section($resource, $infolist, $record, $section), array_combine($viewed->lazy, $viewed->lazy));

            return new RecordView(
                entryUrls: $viewed->states->urls,
                record: $this->values->viewed($resource, $record, $viewed->states),
                resource: $this->schema->of($resource, $this->access->form($resource, [], $record), $this->tables->of($resource), viewed: $viewed),
                lazyEntries: $lazy === [] ? Absent::Property : new Map($lazy),
            );
        }
        $fields = $this->form->fields($resource, $record);
        $states = $this->entries->form($resource, $resource->resolveForm()->entries(), $record, Operation::View);
        $values = $this->values->form($resource, $record, $fields, $states->values->entries, Operation::View);

        return new RecordView(
            ...$this->files->ofForm($resource, $record, $fields, $values->attributes),
            entryUrls: $states->urls,
            record: $values,
            resource: $this->schema->of($resource, $this->actionSchema->form($resource, $fields, $record), $this->tables->of($resource)),
            optionLabels: $this->form->optionLabels($fields, $record, Operation::View),
        );
    }
}
