<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Action\BoundAction;
use Halogen\Collaboration\DocumentAccess;
use Halogen\Collaboration\Documents;
use Halogen\Files\TakesUploads;
use Halogen\Files\Uploads;
use Halogen\Form\Field;
use Halogen\Form\FormTree;
use Halogen\FormPage;
use Halogen\Http\ActionForm;
use Halogen\Http\NestedResources;
use Halogen\Http\PageResource;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\ManagerAccess;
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
        private NestedResources $nested,
        private ResourceAccess $access,
        private RecordForm $form,
        private ActionForm $actionForm,
        private ResourceActions $actions,
        private ManagerAccess $managers,
        private PanelResources $resources,
        private Uploads $uploads,
        private Documents $documents,
        private DocumentAccess $editors,
        private Factory $validator,
    ) {}

    public function __invoke(Request $request): JsonResponse
    {
        [$resource, $field, $place, $action, $record] = $this->target($request);
        $document = $action === null ? $this->documents->of($resource, $record, $field, $place) : null;
        if ($document !== null) {
            $this->editors->join($resource, $resource->scopedQuery()->whereKey($record), $place);
        }
        $file = $this->validator->make(
            ['file' => $request->file('file')],
            ['file' => ['bail', 'required', 'file', ...$field->fileRules()]],
            attributes: ['file' => $field->attribute()],
        )->validate()['file'];
        assert($file instanceof UploadedFile);

        return new JsonResponse($this->uploads->keep($file, Uploads::target($resource->path(), $place, $action), $document));
    }

    /** @return array{\Halogen\Resource<Model>, Field&TakesUploads, string, BoundAction|null, Model|null} */
    private function target(Request $request): array
    {
        [$slug, $page, $name, $key, $run] = array_map(fn (string $part): mixed => $request->query($part), ['resource', 'page', 'field', 'record', 'action']);
        abort_unless($request->query->has('page') xor $request->query->has('resource'), 404);
        $resource = match (true) {
            is_string($slug) => $this->managed($slug) ?? $this->nested->at($slug),
            is_string($page) && $key === null => $this->nested->page($page),
            default => null,
        };
        // The actions of a manager take no file.
        abort_if($resource instanceof ManagedResource && $run !== null, 404);
        abort_if($resource === null || $resource instanceof PageResource && ! $resource->page instanceof FormPage && $run === null || $key !== null && ! is_string($key) || $run !== null && ! is_string($run), 404);

        if ($resource instanceof PageResource) {
            $this->access->authorize($resource, 'viewAny');
        }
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
        $operation = match (true) {
            $action !== null => Operation::Create,
            $resource instanceof PageResource => $resource->operation(),
            default => $record === null ? Operation::Create : Operation::Edit,
        };
        // A field of an item is at `speakers.headshot`, whatever the item. Of two on one column, each page may write its own.
        $written = is_string($name) ? FormTree::chain($fields, $name, $operation) : [];
        $chain = $written === [] && is_string($name) ? FormTree::chain($fields, $name) : $written;
        $field = $chain === [] ? null : $chain[count($chain) - 1];
        abort_unless($field instanceof TakesUploads && $field->takesFiles(), 404);
        abort_if($written === [], 403);

        return [$resource, $field, (string) $name, $action, $record];
    }

    /** The relation manager at the path, such as `customers/6/relations/documents`, whose form a save takes the file from. */
    private function managed(string $path): ?ManagedResource
    {
        if (preg_match('#^(.+)/([^/]+)/relations/([^/]+)$#', $path, $parts) !== 1) {
            return null;
        }
        $holder = $this->nested->at($parts[1]) ?? abort(404);

        return $this->managers->offering($this->resources->bind($holder), rawurldecode($parts[2]), rawurldecode($parts[3]), fn (ManagedResource $viewed): bool => ! $viewed->isReadOnly);
    }
}
