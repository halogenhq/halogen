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
 * An action on a selection, for a user who lists the records. The run asks its policy for each of them. It stops a live
 * validation as `RecordSave` does.
 *
 * @internal
 */
final class BulkActionRequest implements ValidatesWhenResolved
{
    public private(set) BoundAction $action;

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
    ) {
        $this->resource = $resources->get($resource);
    }

    public function validateResolved(): void
    {
        Failure::keepsStatus($this->request);
        // The toast names records, whichever way they were selected.
        $this->access->authorize($this->resource, 'viewAny');
        $this->action = $this->actions->onSelection($this->resource, $this->name);
        if ($this->request->isAttemptingPrecognition()) {
            $this->form->check($this->request, $this->resource, $this->action, $this->input());
        }
    }

    /** @return array<mixed> What the browser sent of the modal. */
    public function input(): array
    {
        $sent = $this->request->request->all()['input'] ?? [];

        return is_array($sent) ? $sent : [];
    }
}
