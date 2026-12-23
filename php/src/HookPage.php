<?php

declare(strict_types=1);

namespace Halogen;

use Illuminate\Database\Eloquent\Model;

/** The page that a render hook's component shows on. */
final readonly class HookPage
{
    /**
     * @param  class-string<Resource<*>>|null  $resource  Whose page it is.
     * @param  Model|null  $record  The record of a View, edit or related page, which the user may open.
     */
    public function __construct(public ?string $resource = null, public ?Model $record = null) {}
}
