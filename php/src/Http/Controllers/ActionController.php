<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\Impersonation;
use Halogen\Accounts\PasswordConfirmation;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\BuiltinAction;
use Halogen\Action\DeleteAction;
use Halogen\Action\FooterAction;
use Halogen\Action\ImpersonateAction;
use Halogen\Action\InputClass;
use Halogen\Action\LinkAction;
use Halogen\Action\ReplicateAction;
use Halogen\Files\FileSaves;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Http\ActionAnswer;
use Halogen\Http\ActionDownloads;
use Halogen\Http\ActionForm;
use Halogen\Http\ActionRequest;
use Halogen\Http\ActionRunner;
use Halogen\Http\ActionStates;
use Halogen\Http\ActionThrottle;
use Halogen\Http\BulkActionRequest;
use Halogen\Http\Catalog;
use Halogen\Http\CopiedRecord;
use Halogen\Http\FieldOptions;
use Halogen\Http\FormChoices;
use Halogen\Http\LiveForm;
use Halogen\Http\RecordEntries;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordValues;
use Halogen\Http\RecordVersion;
use Halogen\Http\RecordWriter;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\SavedRecord;
use Halogen\Icons\IconDrawings;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\RelationLinks;
use Halogen\Resource;
use Halogen\Runs\ActionQueue;
use Halogen\Schema\Absent;
use Halogen\Schema\ActionModal;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\Status;
use Halogen\Support\RecordKey;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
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
        private ActionRunner $runner,
        private ActionThrottle $throttle,
        private ActionAnswer $answer,
        private ActionDownloads $downloads,
        private ActionForm $form,
        private RecordForm $records,
        private RecordValues $values,
        private RecordEntries $entries,
        private PasswordConfirmation $confirmation,
        private ActionQueue $queue,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function record(Request $request, ActionRequest $asked, RecordWriter $writer, SavedRecord $saved, RelationLinks $links, Impersonation $impersonation): Response
    {
        $bound = $asked->action;
        $found = $asked->record ?? throw new LogicException('The route of a record\'s action names its record.');
        $this->confirmation->checkAction($request, $bound, (string) RecordKey::of($found->getRouteKey()));
        if ($this->resource instanceof ManagedResource && $bound->definition instanceof BuiltinAction && ! $bound->definition instanceof ReplicateAction) {
            return $this->manage($request, $this->resource, $writer, $saved, $links, $bound, $found);
        }
        if ($bound->isBuiltin('edit') || $bound->isBuiltin('view')) {
            return redirect($this->resources->url($this->resource, $bound->name === 'edit' ? 'edit' : 'show', $found));
        }
        if ($bound->isBuiltin('delete') || $bound->isBuiltin('force-delete')) {
            return $this->delete($request, $writer, $saved, $bound, $found);
        }
        if ($bound->isBuiltin('restore')) {
            $saved->told($this->resource, 'resources.notifications.restored', $this->runner->onLocked($this->resource, $bound, $found, fn (Model $record): Model => $writer->restore($this->resource, $record), self::seen($request, $this->resource, $bound, $found)));

            return $this->answer->back($this->resource);
        }
        if ($bound->definition instanceof ReplicateAction) {
            return $this->replicate($writer, $saved, $bound, $bound->definition, $found);
        }
        if ($bound->definition instanceof ImpersonateAction && $found instanceof Authenticatable) {
            return Inertia::location($impersonation->link(Auth::user() ?? throw new AuthorizationException, $found));
        }
        $version = self::seen($request, $this->resource, $bound, $found);
        $isLink = ActionDownloads::isLink($this->resource, $bound);
        if (! $isLink) {
            $this->throttle->attempt($this->resource, $bound, $found);
        }
        $sent = $request->request->all();
        if ($bound->own()?->isQueued) {
            $key = (string) RecordKey::of($found->getRouteKey());
            $this->queue->start($this->resource, $bound, [$key], $sent, $version === null ? [] : [$key => $version]);

            return $this->answer->back($this->resource);
        }
        $input = $this->form->submitted($this->resource, $bound, $sent);
        if ($isLink) {
            return Inertia::location($this->downloads->pend($this->resource, $bound->kind, ['action' => $bound->path(), 'values' => $this->form->kept($this->resource, $bound, $sent), 'version' => $version], $found));
        }

        $undo = $bound->undoLog();

        return $this->answer->ran($request, $this->resource, $bound, $this->runner->onRecord($this->resource, $bound, $found, $input, $version, $undo), $undo, $found);
    }

    public function resource(Request $request, ActionRequest $asked, RelationLinks $links): Response
    {
        $bound = $asked->action;
        $this->confirmation->checkAction($request, $bound);
        if ($this->resource instanceof ManagedResource && $bound->definition instanceof BuiltinAction) {
            // Create opens a form, which `store` takes.
            abort_unless($bound->definition instanceof LinkAction, 404);
            $links->link($this->resource, $bound, $this->form->values($this->resource, $bound, $request->request->all()));

            return $this->told($bound->name === 'attach' ? 'relation_managers.attached' : 'relation_managers.associated');
        }
        $isLink = ActionDownloads::isLink($this->resource, $bound);
        if (! $isLink) {
            $this->throttle->attempt($this->resource, $bound);
        }
        if ($bound->own()?->isQueued) {
            $this->queue->start($this->resource, $bound, [], $request->request->all());

            return $this->answer->back($this->resource);
        }
        $input = $this->form->submitted($this->resource, $bound, $request->request->all());
        if ($isLink) {
            return Inertia::location($this->downloads->pend($this->resource, $bound->kind, ['action' => $bound->path(), 'values' => $this->form->kept($this->resource, $bound, $request->request->all())]));
        }

        return $this->answer->ran($request, $this->resource, $bound, $this->runner->onResource($this->resource, $bound, $input));
    }

    public function formState(Request $request, ActionRequest $asked, LiveForm $live): JsonResponse
    {
        return $live->answer($request, $this->resource, $this->form->fields($this->resource, $asked->action), Operation::Create);
    }

    public function bulkFormState(Request $request, BulkActionRequest $asked, LiveForm $live): JsonResponse
    {
        return $live->answer($request, $this->resource, $this->form->fields($this->resource, $asked->action), Operation::Create);
    }

    /** What a record's modal shows of it as it opens. */
    public function modal(Request $request, ActionStates $states, string $record): JsonResponse
    {
        $name = $request->query('action');
        $bound = $this->actions->onRecord($this->resource, is_string($name) ? $name : '');
        $found = $this->find($record);
        $this->access->authorizeAction($this->resource, $bound, $found);
        $own = $bound->own();
        $fields = array_values(array_filter($this->form->fields($this->resource, $bound), fn (Field $field): bool => ! $field->isWriteOnly() && ! $field instanceof FileUpload));
        $fill = $this->fill($request, $bound, $found);
        // A modal takes new files alone, so it starts from none.
        $values = $fill === null ? [] : FileSaves::withoutFiles($fields, $this->values->hydrate($found, $fields, $fill));

        $footers = $bound->footers === [] ? null : $states->of($this->resource, $bound->footers, $found);

        $content = $bound->content();

        return response()->json(new ActionModal(
            content: $content === null ? Absent::Property : $this->entries->content($this->resource, $content, $found),
            description: $own?->modalDescriptionOf === null ? Absent::Property : ($own->modalDescriptionOf)($found),
            fill: $values === [] ? Absent::Property : new Map($this->values->encode($fields, $values)),
            footerActions: $footers ?? Absent::Property,
            heading: $own?->modalHeadingOf === null ? Absent::Property : ($own->modalHeadingOf)($found),
            iconNodes: IconDrawings::in($footers) ?? Absent::Property,
            optionLabels: ($labels = $this->records->labels($fields, $values, Operation::Create))->entries === [] ? Absent::Property : $labels,
        ))->header('Cache-Control', 'no-store');
    }

    public function options(Request $request, ActionRequest $asked, FieldOptions $options, #[RouteParameter('field')] string $field): JsonResponse
    {
        return $this->offered($request, $options, $asked->action, $field);
    }

    public function bulkOptions(Request $request, BulkActionRequest $asked, FieldOptions $options, #[RouteParameter('field')] string $field): JsonResponse
    {
        return $this->offered($request, $options, $asked->action, $field);
    }

    public function download(Request $request, string $record, string $token): Response
    {
        $found = $this->find($record);
        $pending = $this->downloads->claim($request, $this->resource, ActionKind::Record, $token, $found);
        $bound = $this->actions->onRecord($this->resource, $pending['action']);
        abort_unless(ActionDownloads::isLink($this->resource, $bound), 404);
        $this->access->authorizeAction($this->resource, $bound, $found);
        $this->throttle->attempt($this->resource, $bound, $found);
        $result = $this->runner->onRecord($this->resource, $bound, $found, $this->form->withoutPassword($this->resource, $bound, $pending['values']), $pending['version'] ?? null);

        return $this->answer->file($request, $this->resource, $bound, $result, $found);
    }

    public function resourceDownload(Request $request, #[RouteParameter('token')] string $token): Response
    {
        $pending = $this->downloads->claim($request, $this->resource, ActionKind::Resource, $token);
        $bound = $this->actions->onResource($this->resource, $pending['action']);
        abort_unless(ActionDownloads::isLink($this->resource, $bound), 404);
        $this->access->authorizeAction($this->resource, $bound, null);
        $this->throttle->attempt($this->resource, $bound);
        $result = $this->runner->onResource($this->resource, $bound, $this->form->withoutPassword($this->resource, $bound, $pending['values']));

        return $this->answer->file($request, $this->resource, $bound, $result);
    }

    /** A built-in action on a related record. Edit and View open modals, which ask for the record themselves. */
    private function manage(Request $request, ManagedResource $resource, RecordWriter $writer, SavedRecord $saved, RelationLinks $links, BoundAction $bound, Model $found): Response
    {
        if ($bound->isBuiltin('delete')) {
            $deleted = $this->runner->onLocked($resource, $bound, $found, fn (Model $record): Model => $writer->delete($resource, $record, write: $bound->definition instanceof DeleteAction ? $bound->definition->write : null), self::seen($request, $resource, $bound, $found));
            $saved->deleted($resource, $found, $deleted);

            return $this->answer->back($resource);
        }
        abort_unless($bound->isBuiltin('detach') || $bound->isBuiltin('dissociate'), 404);
        $this->runner->onLocked($resource, $bound, $found, fn (Model $record) => $links->unlink($resource, $bound, $record), self::seen($request, $resource, $bound, $found));

        return $this->told($bound->name === 'detach' ? 'relation_managers.detached' : 'relation_managers.dissociated');
    }

    /**
     * The version that a run goes over. Null for any, which an action that requires no version may leave out.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private static function seen(Request $request, Resource $resource, BoundAction $bound, Model $found): ?string
    {
        $sent = trim((string) $request->headers->get('If-Match'));

        return $sent === '' && ! $bound->isVersioned() ? null : RecordVersion::seen($resource, $found, $sent);
    }

    private function told(string $message): Response
    {
        Notification::make(Catalog::current()->message($message))->status(Status::Success)->send();

        return $this->answer->back($this->resource);
    }

    private function delete(Request $request, RecordWriter $writer, SavedRecord $saved, BoundAction $bound, Model $found): Response
    {
        if ($bound->isBuiltin('delete')) {
            $deleted = $this->runner->onLocked($this->resource, $bound, $found, fn (Model $record): Model => $writer->delete($this->resource, $record, write: $bound->definition instanceof DeleteAction ? $bound->definition->write : null), self::seen($request, $this->resource, $bound, $found));
            $saved->deleted($this->resource, $found, $deleted);
        } else {
            $this->runner->onLocked($this->resource, $bound, $found, fn (Model $record) => $writer->forceDelete($this->resource, $record), self::seen($request, $this->resource, $bound, $found));
            $saved->told($this->resource, 'resources.notifications.force_deleted', $found);
        }

        // The list keeps its page, and the record's own page is gone.
        return redirect(ActionAnswer::keepQuery($request, $this->resources->listFrom($this->resource, url()->previous())));
    }

    private function replicate(RecordWriter $writer, SavedRecord $saved, BoundAction $bound, ReplicateAction $action, Model $found): Response
    {
        $copy = $this->runner->onLocked($this->resource, $bound, $found, fn (Model $record): CopiedRecord => $writer->replicate($this->resource, $record, $action));
        $saved->created($this->resource, $copy->record, $copy->left);

        return $this->resource->isSimple() ? $this->answer->back($this->resource) : redirect($saved->url($this->resource, $copy->record));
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

            return InputClass::values($bound->handler->fillFrom($record, $this->form->withoutPassword($this->resource, $bound->parent, $values)));
        }
        $fill = $bound->own()?->fill;

        return $fill === null ? null : InputClass::values($fill($record));
    }

    private function offered(Request $request, FieldOptions $options, BoundAction $bound, string $name): JsonResponse
    {
        $chain = FormChoices::chain($this->form->fields($this->resource, $bound), $name, Operation::Create) ?: abort(404);
        if (array_any($chain, fn (Field $field): bool => ! $field->writesOn(Operation::Create))) {
            throw new AuthorizationException;
        }

        return $options->answer($request, $chain[count($chain) - 1]);
    }

    private function find(string $key): Model
    {
        return RecordQuery::ofRoute($this->resource, $key)->firstOrFail();
    }
}
