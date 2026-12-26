<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\OfferedRecords;
use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Contracts\Validation\ValidatesWhenResolved;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;

/**
 * A related record that the user may create or edit from the field that chooses it. It stops a live validation as
 * `RecordSave` does.
 *
 * @internal
 */
final class OptionSave implements ValidatesWhenResolved
{
    /** Null for a create. */
    public private(set) ?Model $record = null;

    public private(set) OfferedRecords $offered;

    /** @var \Halogen\Resource<Model> */
    public private(set) Resource $related;

    public function __construct(
        private readonly PanelResources $resources,
        private readonly FormChoices $choices,
        private readonly ResourceAccess $access,
        private readonly RecordForm $form,
        private readonly Request $request,
        #[RouteParameter('resource')] private readonly string $resource,
        #[RouteParameter('field')] private readonly string $field,
        #[RouteParameter('key')] private readonly ?string $key = null,
    ) {}

    public function validateResolved(): void
    {
        $resource = $this->resources->get($this->resource);
        [$this->offered, $this->related] = $this->choices->opened(
            $resource,
            $this->field,
            FormChoices::operation($resource, $this->request),
            $this->key === null ? 'createOptionForm' : 'editOptionForm',
            ListQuery::text($this->request->query('parent')),
        );
        $this->record = $this->key === null ? null : $this->choices->editable($this->offered, $this->related, $this->key);
        if ($this->record !== null) {
            $this->access->refuseLocked($this->related, $this->record);
        }
        $this->form->submit($this->request, $this->related, $this->record, $this->key === null ? $this->offered->createForm() : null);
    }
}
