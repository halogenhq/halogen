<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Action\BoundAction;
use Halogen\Form\Field;
use Halogen\Http\ActionForm;
use Halogen\Http\FieldOptions;
use Halogen\Http\LiveForm;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/**
 * What the fields in the dialog of an export or an import ask the server for.
 *
 * @internal
 */
final readonly class TransferOptionsController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    /** @var list<Field> */
    private array $fields;

    public function __construct(PanelResources $resources, ResourceAccess $access, ActionForm $form, #[RouteParameter('resource')] string $resource, #[RouteParameter('transfer')] string $transfer)
    {
        $this->resource = $resources->get($resource);
        $options = ($transfer === 'export' ? $access->exporter($this->resource) : $access->importer($this->resource))?->options;
        $this->fields = $options instanceof BoundAction ? $form->fields($this->resource, $options) : abort(404);
    }

    public function formState(Request $request, LiveForm $live): JsonResponse
    {
        return $live->answer($request, $this->resource, $this->fields, Operation::Create);
    }

    public function options(Request $request, FieldOptions $options, #[RouteParameter('field')] string $field): JsonResponse
    {
        $found = array_find($this->fields, fn (Field $one): bool => $one->name() === $field) ?? abort(404);

        return $options->answer($request, $found);
    }
}
