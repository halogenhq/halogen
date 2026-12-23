<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Action\BoundAction;
use Halogen\Files\Uploads;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\FormPage;
use Halogen\Http\ActionForm;
use Halogen\Http\PageResource;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Illuminate\Contracts\Validation\Factory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Http\UploadedFile;

/**
 * Takes a file ahead of its form's save or its action's run, from a user who may write the field that it is for.
 *
 * @internal
 */
final readonly class UploadController
{
    public const int PER_MINUTE = 60;

    public function __construct(
        private PanelResources $resources,
        private ResourceAccess $access,
        private RecordForm $form,
        private ActionForm $actionForm,
        private ResourceActions $actions,
        private Uploads $uploads,
        private Factory $validator,
    ) {}

    public function __invoke(Request $request): JsonResponse
    {
        [$resource, $field, $action] = $this->target($request);
        $file = $this->validator->make(
            ['file' => $request->file('file')],
            ['file' => ['bail', 'required', 'file', ...$field->fileRules()]],
            attributes: ['file' => $field->attribute()],
        )->validate()['file'];
        assert($file instanceof UploadedFile);

        return new JsonResponse($this->uploads->keep($file, Uploads::target($resource->path(), $field->name(), $action)));
    }

    /** @return array{\Halogen\Resource<Model>, FileUpload, BoundAction|null} */
    private function target(Request $request): array
    {
        [$slug, $page, $name, $key, $run] = array_map(fn (string $part): mixed => $request->query($part), ['resource', 'page', 'field', 'record', 'action']);
        $resource = $page === null
            ? array_find($this->resources->all(), fn (Resource $resource): bool => $resource->path() === $slug)
            : array_find($this->resources->pages(), fn (PageResource $resource): bool => $resource->path() === $page && ($resource->page instanceof FormPage || $run !== null));
        abort_if($resource === null || $request->query->has('page') && ($request->query->has('resource') || $request->query->has('record')) || $key !== null && ! is_string($key) || $run !== null && ! is_string($run), 404);

        $record = $key === null ? null : RecordQuery::ofRoute($resource, $key)->firstOrFail();
        $action = match (true) {
            $run === null => null,
            $record === null => $this->actions->onResource($resource, $run),
            default => $this->actions->onRecord($resource, $run),
        };
        match (true) {
            $action === null && $resource instanceof PageResource => $this->access->authorize($resource, 'update'),
            $action === null => $this->access->authorizeSave($resource, $record),
            default => $this->access->authorizeAction($resource, $action, $record),
        };
        $fields = $action === null ? $this->form->fields($resource, $record) : $this->actionForm->fields($resource, $action);
        $field = array_find($fields, fn (Field $field): bool => $field->name() === $name);
        abort_unless($field instanceof FileUpload, 404);
        abort_unless($field->writesOn(match (true) {
            $action !== null => Operation::Create,
            $resource instanceof PageResource => $resource->operation(),
            default => $record === null ? Operation::Create : Operation::Edit,
        }), 403);

        return [$resource, $field, $action];
    }
}
