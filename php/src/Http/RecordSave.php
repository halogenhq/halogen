<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\SaveButton;
use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Contracts\Validation\ValidatesWhenResolved;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;
use LogicException;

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

    /** The button beside the form's own save that sent it. */
    public private(set) ?SaveButton $button = null;

    /** The one that the update goes over, or null for any. */
    public private(set) ?string $version = null;

    private ?StaleRecord $overtaken = null;

    /** @var \Halogen\Resource<Model> */
    private readonly Resource $resource;

    public function __construct(
        PanelResources $resources,
        private readonly ResourceAccess $access,
        private readonly RecordForm $form,
        private readonly RecordWriter $writer,
        private readonly Request $request,
        #[RouteParameter('resource')] string $resource,
        #[RouteParameter('record')] private readonly ?string $key = null,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function validateResolved(): void
    {
        abort_unless($this->key === null || $this->resource->hasEditPage(), 404);
        $this->record = $this->key === null ? null : RecordQuery::ofRoute($this->resource, $this->key)->firstOrFail();
        $this->access->authorizeSave($this->resource, $this->record);
        $name = $this->request->query('_button');
        if ($name !== null) {
            $this->button = array_find($this->resource->resolveForm()->saveButtons, fn (SaveButton $button): bool => $button->name === $name);
            abort_if($this->button === null, 404);
        }
        // Validating isn't saving, so it goes over no version.
        if ($this->record !== null && ! $this->request->isAttemptingPrecognition()) {
            $this->version = RecordVersion::seen($this->resource, $this->record, $this->request->headers->get('If-Match'));
        }
        try {
            $this->form->submit($this->request, $this->resource, $this->record, button: $this->button);
        } catch (ValidationException $invalid) {
            $this->overtaken = $this->record === null ? null : $this->writer->overtaken($this->resource, $this->record, $this->version);
            if ($this->overtaken === null) {
                throw $invalid;
            }
        }
    }

    /**
     * The record that an update writes.
     *
     * @throws StaleRecord Where another save overtook this one, whose errors wait for its merge.
     */
    public function updated(): Model
    {
        if ($this->overtaken !== null) {
            throw $this->overtaken;
        }

        return $this->record ?? throw new LogicException('The route of an update names its record.');
    }
}
