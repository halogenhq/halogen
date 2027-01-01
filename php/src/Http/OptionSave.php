<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\OfferedRecords;
use Halogen\Resource;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Contracts\Validation\ValidatesWhenResolved;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;
use LogicException;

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

    /** The one that the update goes over, or null for any. */
    public private(set) ?string $version = null;

    private ?StaleRecord $overtaken = null;

    public private(set) OfferedRecords $offered;

    /** @var \Halogen\Resource<Model> */
    public private(set) Resource $related;

    public function __construct(
        public readonly AskedSelect $asked,
        private readonly FormChoices $choices,
        private readonly ResourceAccess $access,
        private readonly RecordForm $form,
        private readonly RecordWriter $writer,
        private readonly Request $request,
        #[RouteParameter('key')] private readonly ?string $key = null,
    ) {}

    public function validateResolved(): void
    {
        [$this->offered, $this->related] = $this->asked->opened($this->key === null ? 'createOptionForm' : 'editOptionForm');
        $this->record = $this->key === null ? null : $this->choices->editable($this->offered, $this->related, $this->key);
        if ($this->record !== null) {
            $this->access->refuseLocked($this->related, $this->record);
            if (! $this->request->isAttemptingPrecognition()) {
                $this->version = RecordVersion::seen($this->related, $this->record, $this->request->headers->get('If-Match'));
            }
        }
        try {
            $this->form->submit($this->request, $this->related, $this->record, $this->key === null ? $this->offered->createForm() : null);
        } catch (ValidationException $invalid) {
            $this->overtaken = $this->record === null ? null : $this->writer->overtaken($this->related, $this->record, $this->version);
            if ($this->overtaken === null) {
                throw $invalid;
            }
        }
    }

    /**
     * As `RecordSave::updated()`.
     *
     * @throws StaleRecord
     */
    public function updated(): Model
    {
        if ($this->overtaken !== null) {
            throw $this->overtaken;
        }

        return $this->record ?? throw new LogicException('The route of an update names its record.');
    }
}
