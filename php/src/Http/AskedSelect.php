<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\BoundAction;
use Halogen\Form\OfferedRecords;
use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;

/**
 * The select whose option form the route asks for: a field of the resource's own form, or of the modal of an action that
 * the user may run.
 *
 * @internal
 */
final readonly class AskedSelect
{
    /** @var \Halogen\Resource<Model> */
    public Resource $resource;

    public function __construct(
        PanelResources $resources,
        private ResourceActions $actions,
        private ResourceAccess $access,
        private ActionForm $form,
        private FormChoices $choices,
        private Request $request,
        #[RouteParameter('resource')] string $resource,
        #[RouteParameter('field')] private string $field,
        #[RouteParameter('action')] private ?string $action = null,
        #[RouteParameter('record')] private ?string $record = null,
        #[RouteParameter('runsOnSelection')] private ?bool $runsOnSelection = null,
    ) {
        $this->resource = $resources->get($resource);
    }

    /**
     * @param  'createOptionForm'|'editOptionForm'  $modal
     * @return array{OfferedRecords, \Halogen\Resource<Model>}
     */
    public function opened(string $modal): array
    {
        $field = $this->action === null
            ? $this->choices->field($this->resource, $this->field, FormChoices::operation($this->resource, $this->request))
            : FormChoices::inModal($this->form->fields($this->resource, $this->authorized($this->action)), $this->field);

        return $this->choices->opened($field, $modal, ListQuery::text($this->request->query('parent')));
    }

    private function authorized(string $name): BoundAction
    {
        if ($this->runsOnSelection === true) {
            $this->access->authorize($this->resource, 'viewAny');

            return $this->actions->onSelection($this->resource, $name);
        }
        $action = $this->record === null ? $this->actions->onResource($this->resource, $name) : $this->actions->onRecord($this->resource, $name);
        $this->access->authorizeAction($this->resource, $action, $this->record === null ? null : RecordQuery::ofRoute($this->resource, $this->record)->firstOrFail());

        return $action;
    }
}
