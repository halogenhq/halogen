<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

use Halogen\Eloquent\ModelCast;
use Illuminate\Database\Eloquent\Model;

/**
 * Casts a related value as a model casts a column of its own.
 *
 * @internal
 */
final class HeldValue extends Model
{
    public static function of(string $name, string $cast, mixed $value = null): self
    {
        return (new self)->mergeCasts([$name => $cast])->forceFill([$name => $value ?? (ModelCast::isJson($cast) ? [] : null)]);
    }
}
