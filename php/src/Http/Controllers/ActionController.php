<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Action\BoundAction;
use Halogen\Action\FooterAction;
use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Conditions;
use Halogen\Form\Field;
use Halogen\Http\ActionAnswer;
use Halogen\Http\ActionDownloads;
use Halogen\Http\ActionRunner;
use Halogen\Http\ActionSchema;
use Halogen\Http\ActionStates;
use Halogen\Http\ActionThrottle;
use Halogen\Http\Catalog;
use Halogen\Http\Failure;
use Halogen\Http\FieldOptions;
use Halogen\Http\Precognition;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordValues;
use Halogen\Http\RecordWriter;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\SavedRecord;
use Halogen\Icons\IconDrawings;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\ActionModal;
use Halogen\Schema\Map;
use Halogen\Schema\Status;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;
use LogicException;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\BadRequestHttpException;

/** @internal */
final readonly class ActionController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        private PanelResources $resources,
        private ResourceActions $actions,
        private ResourceAccess $access,
        private ActionSchema $schema,
        private ActionRunner $runner,
        private ActionThrottle $throttle,
        private ActionAnswer $answer,
        private ActionDownloads $downloads,
        private RecordForm $form,
        private RecordValues $values,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function record(Request $request, RecordWriter $writer, SavedRecord $saved, string $record, string $action): Response
    {
        Failure::keepsStatus($request);
        $bound = $this->actions->onRecord($this->resource, $action);
        $found = $this->find($record);
        $this->access->authorizeAction($this->resource, $bound, $found);
        if ($bound->isBuiltin('edit') || $bound->isBuiltin('view')) {
            return redirect($this->resources->url($this->resource, $bound->name === 'edit' ? 'edit' : 'show', $found));
        }
        if ($bound->isBuiltin('delete')) {
            return $request->isAttemptingPrecognition() ? Precognition::passed() : $this->delete($request, $writer, $bound, $found);
        }
        if ($bound->definition instanceof ReplicateAction) {
            return $request->isAttemptingPrecognition() ? Precognition::passed() : $this->replicate($writer, $saved, $bound, $bound->definition, $found);
        }
        $sent = $request->request->all();
        if ($request->isAttemptingPrecognition()) {
            $this->input($bound, $sent);

            return Precognition::passed();
        }
        $isDownload = $bound->own()->isDownload ?? false;
        if (! $isDownload) {
            $this->throttle->attempt($this->resource, $bound, $found);
        }
        $input = $this->input($bound, $sent);
        $version = $request->query('version');
        $version = is_string($version) && $version !== '' ? $version : null;
        if ($isDownload) {
            $values = array_intersect_key($sent, array_flip([...array_map(fn (Field $field): string => $field->name(), $bound->fields), ...array_filter([$bound->selectedField()])]));

            return Inertia::location($this->downloads->pend($this->resource, $bound, $found, $values, $version));
        }

        return $this->answer->of($request, $this->resource, $this->runner->onRecord($this->resource, $bound, $found, $input, $version));
    }

    public function resource(Request $request, string $action): Response
    {
        Failure::keepsStatus($request);
        $bound = $this->actions->onResource($this->resource, $action);
        $this->access->authorizeAction($this->resource, $bound, null);
        if ($request->isAttemptingPrecognition()) {
            $this->input($bound, $request->request->all());

            return Precognition::passed();
        }
        $this->throttle->attempt($this->resource, $bound);

        return $this->answer->of($request, $this->resource, $this->runner->onResource($this->resource, $bound, $this->input($bound, $request->request->all())));
    }

    /** What a record's modal shows of it as it opens. */
    public function modal(Request $request, ActionStates $states, string $record): JsonResponse
    {
        $name = $request->query('action');
        $bound = $this->actions->onRecord($this->resource, is_string($name) ? $name : '');
        $found = $this->find($record);
        $this->access->authorizeAction($this->resource, $bound, $found);
        $own = $bound->own();
        $fields = array_values(array_filter($this->schema->fields($this->resource, $bound), fn (Field $field): bool => ! $field->isWriteOnly()));
        $fill = $this->fill($request, $bound, $found);
        $values = $fill === null ? [] : $this->values->hydrate($found, $fields, $fill);

        $footers = $bound->footers === [] ? null : $states->of($this->resource, $bound->footers, $found);

        return response()->json(new ActionModal(
            description: $own?->modalDescriptionOf === null ? Absent::Property : ($own->modalDescriptionOf)($found),
            fill: $values === [] ? Absent::Property : new Map($this->values->encode($fields, $values)),
            footerActions: $footers ?? Absent::Property,
            heading: $own?->modalHeadingOf === null ? Absent::Property : ($own->modalHeadingOf)($found),
            iconNodes: IconDrawings::in($footers) ?? Absent::Property,
            optionLabels: ($labels = $this->form->labels($fields, $values))->entries === [] ? Absent::Property : $labels,
        ))->header('Cache-Control', 'no-store');
    }

    public function recordOptions(Request $request, FieldOptions $options, string $record, string $action, string $field): JsonResponse
    {
        $bound = $this->actions->onRecord($this->resource, $action);
        $this->access->authorizeAction($this->resource, $bound, $this->find($record));

        return $this->options($request, $options, $bound, $field);
    }

    public function resourceOptions(Request $request, FieldOptions $options, string $action, string $field): JsonResponse
    {
        $bound = $this->actions->onResource($this->resource, $action);
        $this->access->authorizeAction($this->resource, $bound, null);

        return $this->options($request, $options, $bound, $field);
    }

    public function bulkOptions(Request $request, FieldOptions $options, string $action, string $field): JsonResponse
    {
        $this->access->authorize($this->resource, 'viewAny');

        return $this->options($request, $options, $this->actions->onSelection($this->resource, $action), $field);
    }

    public function download(Request $request, string $record, string $token): Response
    {
        abort_unless($request->hasValidSignature(absolute: false), 403);
        $found = $this->find($record);
        $pending = $this->downloads->claim($this->resource, $found, $token);
        $bound = $this->actions->onRecord($this->resource, $pending['action']);
        abort_unless($bound->own()->isDownload ?? false, 404);
        $this->access->authorizeAction($this->resource, $bound, $found);
        $this->throttle->attempt($this->resource, $bound, $found);
        $result = $this->runner->onRecord($this->resource, $bound, $found, $this->input($bound, $pending['values']), $pending['version']);

        return $result->download ?? throw new LogicException("[{$bound->name}] answered without a file: return ActionResult::download().");
    }

    private function delete(Request $request, RecordWriter $writer, BoundAction $bound, Model $found): Response
    {
        $this->runner->onLocked($this->resource, $bound, $found, fn (Model $record) => $writer->delete($this->resource, $record));
        Notification::make(Catalog::current()->message('resources.deleted'))->status(Status::Success)->send();

        // The list keeps its page, and the record's own page is gone.
        return redirect(ActionAnswer::keepQuery($request, $this->resources->url($this->resource, 'index')));
    }

    private function replicate(RecordWriter $writer, SavedRecord $saved, BoundAction $bound, ReplicateAction $action, Model $found): Response
    {
        $copy = $this->runner->onLocked($this->resource, $bound, $found, fn (Model $record): Model => $writer->replicate($this->resource, $record, $action));
        $saved->toast($this->resource, 'resources.notifications.created', $copy);

        return $this->resource->isSimple() ? $this->answer->back($this->resource) : redirect($saved->url($this->resource, $copy));
    }

    /**
     * What the modal starts from: the record's, or for a footer's action what its parent's modal holds.
     *
     * @return array<string, mixed>|null
     */
    private function fill(Request $request, BoundAction $bound, Model $record): ?array
    {
        if ($bound->parent !== null && $bound->handler instanceof FooterAction) {
            $sent = $request->query('input');
            $values = is_string($sent) && $sent !== '' ? json_decode($sent, true) : [];
            if (! is_array($values)) {
                throw new BadRequestHttpException('The input of the modal is a JSON object.');
            }

            return InputClass::values($bound->handler->fillFrom($record, $this->input($bound->parent, $values)));
        }
        $fill = $bound->own()?->fill;

        return $fill === null ? null : InputClass::values($fill($record));
    }

    /** @param array<mixed> $sent */
    private function input(BoundAction $bound, #[\SensitiveParameter] array $sent): Input
    {
        $values = $this->form->check($this->resource, $this->schema->fields($this->resource, $bound), $sent);
        $selected = $bound->selectedField();

        return $bound->input($selected === null ? $values : [...$values, $selected => $this->selected($sent[$selected] ?? [])]);
    }

    /**
     * The route keys of the ticked rows that the user reaches.
     *
     * @return list<int|string>
     */
    private function selected(mixed $sent): array
    {
        abort_if(! is_array($sent) || count($sent) > $this->resource->resolveTable()->maxSelectableRecords, 422);
        $query = $this->resource->scopedQuery();
        $model = $query->getModel();
        $name = $model->getRouteKeyName();
        $keys = array_filter($sent, fn (mixed $key): bool => (is_int($key) || is_string($key)) && Conditions::takesKey($model, $name, $key));

        /** @var list<int|string> */
        return $query->whereIn($query->qualifyColumn($name), $keys)->orderBy($model->getQualifiedKeyName())->pluck($query->qualifyColumn($name))->all();
    }

    private function options(Request $request, FieldOptions $options, BoundAction $bound, string $field): JsonResponse
    {
        return $options->answer($request, array_find($this->schema->fields($this->resource, $bound), fn (Field $one): bool => $one->name() === $field) ?? abort(404));
    }

    private function find(string $key): Model
    {
        return RecordQuery::ofRoute($this->resource, $key)->firstOrFail();
    }
}
