<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Http\Catalog;
use Illuminate\Contracts\Validation\ValidationRule;

/** @internal */
final class RequiredWith implements ValidationRule
{
    // Laravel runs an implicit rule on a blank value too.
    public bool $implicit = true;

    public function __construct(private readonly string $other) {}

    public function validate(string $attribute, mixed $value, Closure $fail): void
    {
        if (blank($value)) {
            $fail(Catalog::current()->message('validation.required_with', ['values' => $this->other]));
        }
    }
}
