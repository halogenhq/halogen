<?php

declare(strict_types=1);

namespace Halogen\Collaboration;

/**
 * One field of one record, which its editors write together.
 *
 * @internal
 */
final readonly class Document
{
    /**
     * @param  string  $panel  Its path, such as `/admin`.
     * @param  string  $resource  Where its records are, such as `posts`.
     * @param  string  $key  The record's primary key.
     */
    public function __construct(public string $panel, public string $resource, public string $key, public string $field) {}

    /** @return array{panel: string, resource: string, record_key: string, field: string} */
    public function columns(): array
    {
        return ['panel' => $this->panel, 'resource' => $this->resource, 'record_key' => $this->key, 'field' => $this->field];
    }
}
