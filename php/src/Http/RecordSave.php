<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Contracts\Validation\ValidatesWhenResolved;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;

/**
 * A create or an update that the user may do. Laravel stops a live validation once a controller's parameters are
 * resolved, so one that passes here never reaches the write.
 *
 * @internal
 */
final class RecordSave implements ValidatesWhenResolved
{
    /** Null for a create. */
    public private(set) ?Model $record = null;

    /** @var \Halogen\Resource<Model> */
    private readonly Resource $resource;

    public function __construct(
        PanelResources $resources,
        private readonly ResourceAccess $access,
        private readonly RecordForm $form,
        private readonly Request $request,
        #[RouteParameter('resource')] string $resource,
        #[RouteParameter('record')] private readonly ?string $key = null,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function validateResolved(): void
    {
        $this->record = $this->key === null ? null : RecordQuery::ofRoute($this->resource, $this->key)->firstOrFail();
        $this->access->authorize($this->resource, $this->record === null ? 'create' : 'update', $this->record);
        if ($this->request->isAttemptingPrecognition()) {
            $this->form->check($this->request, $this->resource, $this->record);
        } else {
            $this->form->confirmPassword($this->request, $this->resource, $this->record);
        }
    }
}
