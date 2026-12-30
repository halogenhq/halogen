<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\OfferedRecords;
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
        public readonly AskedSelect $asked,
        private readonly FormChoices $choices,
        private readonly ResourceAccess $access,
        private readonly RecordForm $form,
        private readonly Request $request,
        #[RouteParameter('key')] private readonly ?string $key = null,
    ) {}

    public function validateResolved(): void
    {
        [$this->offered, $this->related] = $this->asked->opened($this->key === null ? 'createOptionForm' : 'editOptionForm');
        $this->record = $this->key === null ? null : $this->choices->editable($this->offered, $this->related, $this->key);
        if ($this->record !== null) {
            $this->access->refuseLocked($this->related, $this->record);
        }
        $this->form->submit($this->request, $this->related, $this->record, $this->key === null ? $this->offered->createForm() : null);
    }
}
