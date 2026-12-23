<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\BoundAction;
use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Contracts\Validation\ValidatesWhenResolved;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;

/**
 * An action that the user may run, on the record that the route names or on none. It stops a live validation as
 * `RecordSave` does.
 *
 * @internal
 */
final class ActionRequest implements ValidatesWhenResolved
{
    public private(set) BoundAction $action;

    /** Null for an action on no record. */
    public private(set) ?Model $record = null;

    /** @var \Halogen\Resource<Model> */
    private readonly Resource $resource;

    public function __construct(
        PanelResources $resources,
        private readonly ResourceActions $actions,
        private readonly ResourceAccess $access,
        private readonly ActionForm $form,
        private readonly Request $request,
        #[RouteParameter('resource')] string $resource,
        #[RouteParameter('action')] private readonly string $name,
        #[RouteParameter('record')] private readonly ?string $key = null,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function validateResolved(): void
    {
        Failure::keepsStatus($this->request);
        $this->action = $this->key === null ? $this->actions->onResource($this->resource, $this->name) : $this->actions->onRecord($this->resource, $this->name);
        $this->record = $this->key === null ? null : RecordQuery::ofRoute($this->resource, $this->key)->firstOrFail();
        if (array_any(['attach', 'associate', 'detach', 'dissociate'], $this->action->isBuiltin(...))) {
            Failure::goesBack($this->request);
        }
        $this->access->authorizeAction($this->resource, $this->action, $this->record);
        if ($this->request->isAttemptingPrecognition()) {
            $this->form->check($this->request, $this->resource, $this->action, $this->request->request->all());
        }
    }
}
