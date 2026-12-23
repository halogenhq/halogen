<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\LiveForm;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/**
 * Runs what a live field does to the others, for a user who may save the form.
 *
 * @internal
 */
final readonly class FormStateController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(PanelResources $resources, private ResourceAccess $access, private RecordForm $form, private LiveForm $live, #[RouteParameter('resource')] string $resource)
    {
        $this->resource = $resources->get($resource);
    }

    public function __invoke(Request $request): JsonResponse
    {
        $request->validate(['action' => 'required|in:create,update']);
        $isCreate = $request->string('action')->value() === 'create';
        $key = $request->input('key');
        $record = $isCreate ? null : RecordQuery::ofRoute($this->resource, is_scalar($key) ? (string) $key : '')->firstOrFail();
        $this->access->authorize($this->resource, $isCreate ? 'create' : 'update', $record);

        return $this->live->answer($request, $this->resource, $this->form->fields($this->resource, $record), $isCreate ? Operation::Create : Operation::Edit);
    }
}
