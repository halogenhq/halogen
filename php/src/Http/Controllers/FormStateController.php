<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\PasswordConfirmation;
use Halogen\Action\ActionResult;
use Halogen\Action\BoundAction;
use Halogen\Action\FormAction;
use Halogen\ActivityLog\ActivityRecorder;
use Halogen\Eloquent\Columns;
use Halogen\Events\ActionRan;
use Halogen\Http\ActionForm;
use Halogen\Http\ActionSchema;
use Halogen\Http\ActionThrottle;
use Halogen\Http\LiveForm;
use Halogen\Http\PageResource;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\SafeUrl;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\FormActionResult;
use Halogen\Schema\Operation;
use Halogen\Support\Dispatch;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use LogicException;

/**
 * Runs what a live field or a form's action does to the fields, for a user who may save the form.
 *
 * @internal
 */
final readonly class FormStateController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        PanelResources $resources,
        private ResourceAccess $access,
        private RecordForm $form,
        private LiveForm $live,
        private PasswordConfirmation $confirmation,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function change(Request $request): JsonResponse
    {
        $record = $this->saved($request);

        return $this->live->answer($request, $this->resource, $this->form->fields($this->resource, $record), $this->operation($record));
    }

    public function run(Request $request, ActionSchema $schema, ActionForm $modal, ResourceActions $actions, ActionThrottle $throttle, PanelDefinition $panel, ActivityRecorder $log, #[RouteParameter('action')] string $action): JsonResponse
    {
        $record = $this->saved($request);
        $operation = $this->operation($record);
        $seen = $this->form->fields($this->resource, $record);
        $bound = $actions->ofForm($this->resource, $schema->form($this->resource, $seen, $record), $operation)->find($action);
        $handler = $bound?->handler;
        abort_if($bound === null || ! $handler instanceof FormAction, 404);
        $this->access->authorizeAction($this->resource, $bound, $record);
        $this->confirmation->checkAction($request, $bound);
        $throttle->attempt($this->resource, $bound, $record);

        $input = $modal->input($this->resource, $bound, $request->array('input'));
        $state = $this->live->state($request, $this->resource, $seen, $operation);
        $result = $handler->handle($state, new Columns($handler->model()), $input);
        $redirect = self::redirect($bound, $result);
        $record === null ? $log->ran($this->resource, $bound->name) : $log->write($this->resource, $bound->name, $record, $record);
        Dispatch::event($record === null
            ? PageResource::ran($panel->id, $this->resource, $bound->name)
            : new ActionRan($panel->id, $this->resource::class, $record, $bound->name, Auth::id(), []));

        return response()->json(new FormActionResult(
            $state->patch(),
            notification: $result?->notification?->toSchema() ?? Absent::Property,
            redirect: $redirect ?? Absent::Property,
        ));
    }

    /** The record of an edit page's form, or null for another page's, once the user may save it. */
    private function saved(Request $request): ?Model
    {
        if ($this->resource instanceof PageResource) {
            $this->access->authorize($this->resource, 'update');

            return null;
        }
        $request->validate(['action' => 'required|in:create,update']);
        $isCreate = $request->string('action')->value() === 'create';
        $key = $request->input('key');
        $record = $isCreate ? null : RecordQuery::ofRoute($this->resource, is_scalar($key) ? (string) $key : '')->firstOrFail();
        $this->access->authorizeSave($this->resource, $record);

        return $record;
    }

    private function operation(?Model $record): Operation
    {
        return match (true) {
            $this->resource instanceof PageResource => $this->resource->operation(),
            $record === null => Operation::Create,
            default => Operation::Edit,
        };
    }

    private static function redirect(BoundAction $action, ?ActionResult $result): ?string
    {
        if ($result?->download !== null || $result?->revealed !== null || $result?->isExternal || $result?->opensInNewTab) {
            throw new LogicException("[{$action->name}] runs in a form, whose page can only visit another: answer with redirect().");
        }
        $url = $result?->redirect;
        if ($url !== null && ! SafeUrl::isSafe($url)) {
            throw new LogicException("[{$action->name}] can't lead to [{$url}]: only to a relative URL, or one whose scheme is http, https, mailto or tel.");
        }

        return $url;
    }
}
