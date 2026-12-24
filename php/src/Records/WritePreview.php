<?php

declare(strict_types=1);

namespace Halogen\Records;

use Illuminate\Database\Eloquent\Model;

/**
 * What a save would write.
 *
 * @internal
 */
final readonly class WritePreview
{
    /**
     * @param  Exposed  $at  The resource as the save has it.
     * @param  Model|null  $before  Null for a create.
     * @param  Model  $after  The record as the values would leave it, which nothing saved.
     * @param  array<string, mixed>  $values  By the form's fields.
     */
    public function __construct(public Exposed $at, public ?Model $before, public Model $after, public array $values, public int|string|null $version = null) {}
}
