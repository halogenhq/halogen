<?php

declare(strict_types=1);

namespace Halogen\Collaboration;

use Halogen\Form\Field;
use Halogen\Form\RichEditor;
use Halogen\Http\PageResource;
use Halogen\PanelDefinition;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Support\RecordKey;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Eloquent\Model;

/**
 * The document that a field of a form shares with the other editors of its record.
 *
 * @internal
 */
#[Scoped]
final readonly class Documents
{
    public function __construct(private PanelDefinition $panel) {}

    /**
     * Null for a field that each user writes alone. A page and a relation manager open no document.
     *
     * @param  Resource<*>  $resource
     * @param  string  $place  Where the field is in the form.
     */
    public function of(Resource $resource, ?Model $record, Field $field, string $place): ?Document
    {
        $isShared = $this->panel->collaboration->keepsDrafts && $field instanceof RichEditor && $field->isShared() && $place === $field->name()
            && ! $resource instanceof PageResource && ! $resource instanceof ManagedResource;

        return $isShared && $record?->exists === true
            ? new Document($this->panel->address(), $resource->path(), (string) RecordKey::of($record->getKey()), $place)
            : null;
    }
}
