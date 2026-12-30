<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Files\RecordFiles;
use Halogen\Http\ActionAnswer;
use Halogen\Http\ActionSchema;
use Halogen\Http\AskedSelect;
use Halogen\Http\Catalog;
use Halogen\Http\FormChoices;
use Halogen\Http\OptionSave;
use Halogen\Http\RecordEntries;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordValues;
use Halogen\Http\RecordWriter;
use Halogen\Http\RelatedRecords;
use Halogen\Http\StaleRecord;
use Halogen\Icons\IconDrawings;
use Halogen\PanelResources;
use Halogen\Schema\Absent;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\OptionForm;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Inertia\Inertia;
use LogicException;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/**
 * Creates and edits a related record from the field that chooses it. The related resource decides everything: its policy,
 * the fields that the user sees, its rules, its hooks and its events.
 *
 * @internal
 */
final readonly class OptionFormController
{
    public function __construct(
        private PanelResources $resources,
        private FormChoices $choices,
        private ActionAnswer $answer,
        private RelatedRecords $related,
        private ActionSchema $actionSchema,
        private RecordForm $form,
        private RecordValues $values,
        private RecordEntries $entries,
        private RecordWriter $writer,
        private RecordFiles $files,
    ) {}

    public function create(AskedSelect $asked): JsonResponse
    {
        [$offered, $related] = $asked->opened('createOptionForm');
        $form = $offered->createForm() ?? $related->resolveForm();
        $fields = $this->form->fields($related, null, $offered->createForm());

        $schema = $form->toSchema($this->actionSchema->form($related, $fields, null), $this->choices->grant());

        return response()->json(new OptionForm(
            ...$this->files->ofForm($related, null, $fields, []),
            form: $schema,
            heading: $this->heading('resources.pages.create.title', ['label' => $related->modelLabel()]),
            optionLabels: $this->form->optionLabels($fields, null, Operation::Create),
            resource: $related->path(),
            resourceUrl: $this->resources->url($related, 'index'),
            iconNodes: IconDrawings::in($schema) ?? Absent::Property,
        ));
    }

    public function store(Request $request, OptionSave $save): Response
    {
        $attributes = $this->form->validate($request->all(), $save->related, null, $save->offered->createForm());

        return $this->choose($save, $this->writer->create($save->related, $attributes, $save->offered->createForm()));
    }

    public function edit(AskedSelect $asked, #[RouteParameter('key')] string $key): JsonResponse
    {
        [$offered, $related] = $asked->opened('editOptionForm');
        $record = $this->choices->editable($offered, $related, $key);
        $fields = $this->form->fields($related, $record);
        $entries = $this->entries->form($related, $related->resolveForm()->entries(), $record, Operation::Edit);
        $values = $this->values->form($related, $record, $fields, $entries->values->entries);

        $schema = $related->resolveForm()->toSchema($this->actionSchema->editForm($related, $fields, $record), $this->choices->grant());

        return response()->json(new OptionForm(
            ...$this->files->ofForm($related, $record, $fields, $values->attributes),
            form: $schema,
            heading: $this->heading('resources.pages.edit.title', ['title' => $related->modelLabel()]),
            optionLabels: $this->form->optionLabels($fields, $record, Operation::Edit),
            resource: $related->path(),
            resourceUrl: $this->resources->url($related, 'index'),
            iconNodes: IconDrawings::in($schema) ?? Absent::Property,
            // The page around the modal has a version of its own record, so this one sends none.
            record: new Map(array_diff_key($values->attributes, $related->hasVersionCheck() ? ['version' => true] : [])),
            recordKey: $this->routeKey($record),
        ));
    }

    public function update(Request $request, OptionSave $save): Response
    {
        $record = $save->record ?? throw new LogicException('The route of an update names its record.');
        try {
            return $this->choose($save, $this->writer->update($save->related, $record, $request->all(), isWhole: true));
        } catch (StaleRecord $stale) {
            throw new ConflictHttpException($stale->getMessage(), $stale);
        }
    }

    private function choose(OptionSave $save, Model $record): Response
    {
        $option = $this->related->option($save->offered, $record->refresh());
        Inertia::flash('option', json_decode((string) json_encode($option, JSON_THROW_ON_ERROR), true));

        return $this->answer->back($save->asked->resource);
    }

    /** @param array<string, string> $names */
    private function heading(string $message, array $names): string
    {
        return Str::ucfirst(Catalog::current()->message($message, $names));
    }

    private function routeKey(Model $record): string|Absent
    {
        $key = $record->getRouteKey();

        return is_scalar($key) ? (string) $key : Absent::Property;
    }
}
